// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Unison lyrics provider port: metadata search first, then the video id path.

use crate::net::{blocking_client, dig, get_json};
use serde_json::Value;

const API_BASE_URL: &str = "https://unison.boidu.dev/";
const MAX_SEARCH_RESULTS: usize = 5;

#[derive(Clone)]
#[allow(dead_code)]
struct Entry {
    id: i64,
    video_id: Option<String>,
    lyrics: String,
}

pub fn get_lyrics(
    video_id: Option<&str>,
    title: &str,
    artist: &str,
    album: Option<&str>,
    duration_seconds: i64,
) -> Option<String> {
    let clean_title = title.trim();
    let clean_artist = artist.trim();
    if clean_title.is_empty() || clean_artist.is_empty() {
        return None;
    }

    let entry = fetch_entry(video_id, clean_title, clean_artist, album, duration_seconds)?;
    Some(entry.lyrics)
}

fn fetch_entry(
    video_id: Option<&str>,
    title: &str,
    artist: &str,
    album: Option<&str>,
    duration_seconds: i64,
) -> Option<Entry> {
    let clean_title = title.trim();
    let clean_artist = artist.trim();
    if clean_title.is_empty() || clean_artist.is_empty() {
        return None;
    }

    if let Some(entry) = search_entries(clean_title, clean_artist, album, duration_seconds).first() {
        return Some(entry.clone());
    }

    let clean_video_id = video_id.map(str::trim).filter(|v| !v.is_empty())?;
    fetch_by_video_id(clean_video_id)
}

fn fetch_by_video_id(video_id: &str) -> Option<Entry> {
    let client = blocking_client();
    let url = format!(
        "{}lyrics?v={}",
        API_BASE_URL,
        urlencode(video_id)
    );
    let body = get_json(&client, &url)?;
    if body.get("success").and_then(|v| v.as_bool()) != Some(true) {
        return None;
    }
    let data = dig(&body, &["data"])?;
    let lyrics = data.get("lyrics").and_then(|v| v.as_str())?;
    if lyrics.trim().is_empty() {
        return None;
    }
    Some(Entry {
        id: data.get("id").and_then(|v| v.as_i64()).unwrap_or(0),
        video_id: data.get("videoId").and_then(|v| v.as_str()).map(str::to_string),
        lyrics: lyrics.to_string(),
    })
}

fn fetch_by_id(id: i64) -> Option<Entry> {
    let client = blocking_client();
    let url = format!("{}lyrics/{}", API_BASE_URL, id);
    let body = get_json(&client, &url)?;
    if body.get("success").and_then(|v| v.as_bool()) != Some(true) {
        return None;
    }
    let data = dig(&body, &["data"])?;
    let lyrics = data.get("lyrics").and_then(|v| v.as_str())?;
    if lyrics.trim().is_empty() {
        return None;
    }
    Some(Entry {
        id,
        video_id: data.get("videoId").and_then(|v| v.as_str()).map(str::to_string),
        lyrics: lyrics.to_string(),
    })
}

fn search_entries(
    title: &str,
    artist: &str,
    album: Option<&str>,
    duration_seconds: i64,
) -> Vec<Entry> {
    let mut url = format!(
        "{}lyrics/search?song={}&artist={}",
        API_BASE_URL,
        urlencode(title),
        urlencode(artist)
    );
    if let Some(album) = album.map(str::trim).filter(|a| !a.is_empty()) {
        url.push_str(&format!("&album={}", urlencode(album)));
    }
    if duration_seconds > 0 {
        url.push_str(&format!("&duration={}", duration_seconds));
    }
    url.push_str(&format!("&limit={}", MAX_SEARCH_RESULTS));

    let client = blocking_client();
    let body = match get_json(&client, &url) {
        Some(v) => v,
        None => return Vec::new(),
    };
    if body.get("success").and_then(|v| v.as_bool()) != Some(true) {
        return Vec::new();
    }
    let summaries = match body.get("data").and_then(|v| v.as_array()) {
        Some(s) => s,
        None => return Vec::new(),
    };

    let mut entries: Vec<Entry> = Vec::new();
    for summary in summaries {
        if entries.len() >= MAX_SEARCH_RESULTS {
            break;
        }
        let entry = summary
            .get("lyrics")
            .and_then(|v| v.as_str())
            .filter(|l| !l.trim().is_empty())
            .map(|lyrics| Entry {
                id: summary.get("id").and_then(|v| v.as_i64()).unwrap_or(0),
                video_id: summary.get("videoId").and_then(|v| v.as_str()).map(str::to_string),
                lyrics: lyrics.to_string(),
            });
        let entry = match entry {
            Some(e) => Some(e),
            None => summary
                .get("videoId")
                .and_then(|v| v.as_str())
                .filter(|v| !v.is_empty())
                .and_then(fetch_by_video_id)
                .or_else(|| {
                    summary
                        .get("id")
                        .and_then(Value::as_i64)
                        .and_then(fetch_by_id)
                }),
        };
        if let Some(entry) = entry {
            entries.push(entry);
        }
    }
    entries
}

fn urlencode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.as_bytes() {
        let c = *byte as char;
        if c.is_ascii_alphanumeric() || "-_.~".contains(c) {
            out.push(c);
        } else {
            out.push_str(&format!("%{:02X}", byte));
        }
    }
    out
}
