// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! YouLyPlus lyrics provider port: TTML endpoint first, LRC v2 endpoint as
//! fallback, mirrored across several hosts.

use crate::net::{blocking_client, dig};
use serde_json::Value;

const TTML_PATH: &str = "v1/ttml/get";
const LYRICS_PATH: &str = "v2/lyrics/get";

const BASE_URLS: [&str; 5] = [
    "https://lyricsplus.binimum.org/",
    "https://lyricsplus.prjktla.my.id/",
    "https://lyricsplus.prjktla.workers.dev/",
    "https://lyricsplus.atomix.one/",
    "https://lyricsplus-seven.vercel.app/",
];

pub fn get_lyrics(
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
    let clean_album = album.map(str::trim).unwrap_or("");

    fetch_ttml(clean_title, clean_artist, clean_album, duration_seconds)
        .or_else(|| fetch_lyrics_as_lrc(clean_title, clean_artist, clean_album, duration_seconds))
}

fn fetch_ttml(title: &str, artist: &str, album: &str, duration_seconds: i64) -> Option<String> {
    fetch_from_mirrors(TTML_PATH, title, artist, album, duration_seconds, |body| {
        let trimmed = body.trim();
        if trimmed.starts_with('<') {
            return Some(trimmed.to_string());
        }
        let ttml = dig(&serde_json::from_str::<Value>(body).ok()?, &["ttml"])
            .and_then(|v| v.as_str())?
            .trim()
            .to_string();
        if !ttml.is_empty() && ttml.starts_with('<') {
            Some(ttml)
        } else {
            None
        }
    })
}

fn fetch_lyrics_as_lrc(
    title: &str,
    artist: &str,
    album: &str,
    duration_seconds: i64,
) -> Option<String> {
    fetch_from_mirrors(LYRICS_PATH, title, artist, album, duration_seconds, |body| {
        to_lyrics_text(&serde_json::from_str::<Value>(body).ok()?)
    })
}

fn fetch_from_mirrors(
    path: &str,
    title: &str,
    artist: &str,
    album: &str,
    duration_seconds: i64,
    decode: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    let client = blocking_client();
    for base_url in BASE_URLS {
        let mut url = format!(
            "{}{}?title={}&artist={}",
            base_url,
            path,
            urlencode(title),
            urlencode(artist)
        );
        if !album.is_empty() {
            url.push_str(&format!("&album={}", urlencode(album)));
        }
        if duration_seconds > 0 {
            url.push_str(&format!("&duration={}", duration_seconds));
        }
        if let Ok(response) = client.get(&url).send() {
            if !response.status().is_success() {
                continue;
            }
            if let Ok(body) = response.text() {
                if let Some(lyrics) = decode(&body) {
                    if !lyrics.trim().is_empty() {
                        return Some(lyrics);
                    }
                }
            }
        }
    }
    None
}

fn to_lyrics_text(response: &Value) -> Option<String> {
    let lyrics = response.get("lyrics").and_then(|v| v.as_array())?;
    if lyrics.is_empty() {
        return None;
    }

    let timed_lines: Vec<&Value> = lyrics
        .iter()
        .filter(|line| line.get("time").and_then(|v| v.as_i64()).is_some())
        .collect();
    if !timed_lines.is_empty() {
        let mut out = String::new();
        for line in timed_lines {
            let time = line.get("time").and_then(|v| v.as_i64()).unwrap_or(0);
            out.push_str(&format_lrc_timestamp(time, true));
            let line_type = line.get("type").and_then(|v| v.as_str()).unwrap_or("");
            let syllables = line.get("syllabus").and_then(|v| v.as_array());
            let usable: Vec<(i64, String)> = syllables
                .map(|items| {
                    items
                        .iter()
                        .filter(|s| {
                            s.get("text")
                                .and_then(|v| v.as_str())
                                .map(|t| !t.trim().is_empty())
                                .unwrap_or(false)
                                && s.get("time").and_then(|v| v.as_i64()).is_some()
                        })
                        .map(|s| {
                            (
                                s.get("time").and_then(|v| v.as_i64()).unwrap_or(0),
                                s.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                            )
                        })
                        .collect()
                })
                .unwrap_or_default();

            if line_type.eq_ignore_ascii_case("word") && !usable.is_empty() {
                for (time, text) in usable {
                    out.push_str(&format_lrc_timestamp(time, false));
                    out.push_str(&text);
                }
            } else {
                out.push_str(line.get("text").and_then(|v| v.as_str()).unwrap_or(""));
            }
            out.push('\n');
        }
        if !out.trim().is_empty() {
            return Some(out);
        }
    }

    let plain: Vec<&str> = lyrics
        .iter()
        .filter_map(|line| line.get("text").and_then(|v| v.as_str()))
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .collect();
    let joined = plain.join("\n");
    if joined.trim().is_empty() {
        None
    } else {
        Some(joined)
    }
}

fn format_lrc_timestamp(time_ms: i64, bracketed: bool) -> String {
    let safe_time = time_ms.max(0);
    let minutes = safe_time / 60000;
    let seconds = (safe_time % 60000) / 1000;
    let millis = safe_time % 1000;
    let timestamp = format!("{:02}:{:02}.{:03}", minutes, seconds, millis);
    if bracketed {
        format!("[{}]", timestamp)
    } else {
        format!("<{}>", timestamp)
    }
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
