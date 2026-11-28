// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Paxsenix lyrics provider port: Apple Music catalog search (AMP) followed by
//! NetEase, Spotify and Musixmatch mirrors on lyrics.paxsenix.org.

use crate::net::{blocking_client, dig, get_json, get_text};
use serde_json::Value;

const BASE_URL: &str = "https://lyrics.paxsenix.org/";
const AMP_BASE_URL: &str = "https://amp-api.music.apple.com";

const AMP_TOKEN: &str = "eyJhbGciOiJFUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6IldlYlBsYXlLaWQifQ.eyJpc3MiOiJBTVBXZWJQbGF5IiwiaWF0IjoxNzc0NDU2MzgyLCJleHAiOjE3ODE3MTM5ODIsInJvb3RfaHR0cHNfb3JpZ2luIjpbImFwcGxlLmNvbSJdfQ.4n8qYF4qa18sL1E0G9A3qX35cD8wQ-IJcS9Bh8ZT8JV_yLBtVq46B-9-2ZS3EvWHuw3yK9BYFYAhAdTaDm38vQ";

const AMP_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36";

const LYRICS_CONTENT_KEYS: [&str; 8] = [
    "lyrics", "lrc", "content", "text", "plainLyrics", "syncedLyrics", "line", "lyric",
];

pub fn get_lyrics(title: &str, artist: &str, duration_seconds: i64) -> Option<String> {
    get_apple_music_lyrics(title, artist, duration_seconds)
        .or_else(|| get_netease_lyrics(title, artist, duration_seconds))
        .or_else(|| get_spotify_lyrics(title, artist, duration_seconds))
        .or_else(|| get_musixmatch_lyrics(title, artist, duration_seconds))
}

fn resolve_duration_ms(duration: i64) -> i64 {
    if duration <= 0 {
        0
    } else if duration > 360_000 {
        // Already in milliseconds.
        duration
    } else {
        duration * 1000
    }
}

fn get_apple_music_lyrics(title: &str, artist: &str, duration_seconds: i64) -> Option<String> {
    let duration_ms = resolve_duration_ms(duration_seconds);
    let song_id = search_apple_music_id(title, artist, duration_ms)?;
    let client = blocking_client();

    // TTML first.
    let ttml_url = format!(
        "{}apple-music/lyrics?id={}&ttml=true",
        BASE_URL,
        urlencode(&song_id)
    );
    let response = client.get(&ttml_url).send().ok()?;
    if response.status().is_success() {
        let raw_body = response.text().ok()?.trim().to_string();
        if raw_body.starts_with("<tt") || raw_body.starts_with("<?xml") {
            return Some(raw_body);
        }
        if let Ok(data) = serde_json::from_str::<Value>(&raw_body) {
            if let Some(content) = data.get("content").and_then(|v| v.as_str()) {
                if content.contains("<tt") || content.contains("<?xml") {
                    return Some(content.to_string());
                }
            }
        }
    }

    // LRC fallback.
    let lrc_url = format!("{}apple-music/lyrics?id={}", BASE_URL, urlencode(&song_id));
    let json_body = get_json(&client, &lrc_url)?;
    let content = dig(&json_body, &["content"])?.as_array()?;
    if content.is_empty() {
        return None;
    }
    let mut lrc = String::new();
    for line in content {
        let timestamp = line.get("timestamp").and_then(|v| v.as_i64()).unwrap_or(0);
        let text = line
            .get("text")
            .and_then(|v| v.as_array())
            .map(|words| {
                words
                    .iter()
                    .filter_map(|w| w.get("text").and_then(|v| v.as_str()))
                    .map(str::trim)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        let minutes = timestamp / 1000 / 60;
        let seconds = (timestamp / 1000) % 60;
        let hundredths = (timestamp % 1000) / 10;
        lrc.push_str(&format!(
            "[{:02}:{:02}.{:02}]{}\n",
            minutes, seconds, hundredths, text
        ));
    }
    if lrc.trim().is_empty() {
        None
    } else {
        Some(lrc)
    }
}

fn search_apple_music_id(title: &str, artist: &str, duration_ms: i64) -> Option<String> {
    let query = format!("{} {}", title, artist);
    let client = blocking_client();
    let url = format!(
        "{}/v1/catalog/us/search?term={}&types=songs&limit=10",
        AMP_BASE_URL,
        urlencode(&query)
    );
    let response = client
        .get(&url)
        .header("Authorization", format!("Bearer {}", AMP_TOKEN))
        .header("Origin", "https://music.apple.com")
        .header("Referer", "https://music.apple.com/")
        .header("User-Agent", AMP_USER_AGENT)
        .send()
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let root: Value = response.json().ok()?;
    let songs = dig(&root, &["results", "songs", "data"])?.as_array()?;
    if songs.is_empty() {
        return None;
    }

    let mut best: Option<(i64, String)> = None;
    for song in songs {
        let attrs = song.get("attributes")?;
        let song_id = song.get("id").and_then(|v| v.as_str())?;
        let name = attrs.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let artist_name = attrs.get("artistName").and_then(|v| v.as_str()).unwrap_or("");
        let dur = attrs.get("durationInMillis").and_then(|v| v.as_i64()).unwrap_or(0);

        let mut score = 0i64;
        if name.eq_ignore_ascii_case(title) {
            score += 20;
        } else if name.to_lowercase().contains(&title.to_lowercase())
            || title.to_lowercase().contains(&name.to_lowercase())
        {
            score += 10;
        }
        if artist_name.eq_ignore_ascii_case(artist) {
            score += 15;
        } else if artist_name.to_lowercase().contains(&artist.to_lowercase())
            || artist.to_lowercase().contains(&artist_name.to_lowercase())
        {
            score += 5;
        }
        if duration_ms > 0 && dur > 0 {
            let diff = (dur - duration_ms).abs();
            if diff < 3_000 {
                score += 10;
            } else if diff < 10_000 {
                score += 5;
            }
        }

        if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
            best = Some((score, song_id.to_string()));
        }
    }

    let (score, id) = best?;
    if score < 12 {
        return None;
    }
    Some(id)
}

fn get_netease_lyrics(title: &str, artist: &str, duration_seconds: i64) -> Option<String> {
    let duration_ms = resolve_duration_ms(duration_seconds);
    let query = format!("{} {}", title, artist);
    let client = blocking_client();
    let search_url = format!("{}netease/search?q={}", BASE_URL, urlencode(&query));
    let search = get_json(&client, &search_url)?;
    let songs = dig(&search, &["result", "songs"])?.as_array()?;

    let best_match = if duration_ms > 0 {
        songs
            .iter()
            .enumerate()
            .min_by_key(|(_, song)| {
                let d = song.get("duration").and_then(|v| v.as_i64()).unwrap_or(0);
                (d - duration_ms).abs()
            })
            .map(|(index, _)| index)
    } else {
        Some(0)
    };

    let index = best_match?;
    let song = songs.get(index)?;
    let id = song.get("id").and_then(|v| v.as_i64())?;
    let song_duration = song.get("duration").and_then(|v| v.as_i64()).unwrap_or(0);
    let diff = (song_duration - duration_ms).abs();
    if duration_ms > 0 && diff >= 10_000 {
        return None;
    }

    let lyrics_url = format!("{}netease/lyrics?id={}&word=true", BASE_URL, id);
    let lyrics_body = get_json(&client, &lyrics_url)?;

    // Try word-by-word (klyric) first.
    let klyric = dig(&lyrics_body, &["klyric", "lyric"]).and_then(|v| v.as_str());
    if let Some(lyrics) = klyric.filter(|s| !s.trim().is_empty()) {
        return Some(lyrics.to_string());
    }
    let lrc = dig(&lyrics_body, &["lrc", "lyric"]).and_then(|v| v.as_str());
    lrc.filter(|s| !s.trim().is_empty()).map(str::to_string)
}

fn get_spotify_lyrics(title: &str, artist: &str, duration_seconds: i64) -> Option<String> {
    let duration_ms = resolve_duration_ms(duration_seconds);
    let query = format!("{} {}", title, artist);
    let client = blocking_client();
    let url = format!("{}spotify/search?q={}", BASE_URL, urlencode(&query));
    let body = get_json(&client, &url)?;
    let items = body.as_array()?;

    let best_match = if duration_ms > 0 {
        items
            .iter()
            .enumerate()
            .min_by_key(|(_, item)| (duration_ms_of(item) - duration_ms).abs())
            .map(|(index, _)| index)
    } else {
        Some(0)
    };

    let item = items.get(best_match?)?;
    let real_id = item
        .get("id")
        .or_else(|| item.get("trackId"))
        .and_then(|v| v.as_str())?;
    let diff = (duration_ms_of(item) - duration_ms).abs();
    if duration_ms > 0 && diff >= 10_000 {
        return None;
    }

    let lyrics_url = format!("{}spotify/lyrics?id={}", BASE_URL, urlencode(real_id));
    let body = get_text(&client, &lyrics_url)?;
    clean_json_lyrics(&body)
}

fn get_musixmatch_lyrics(title: &str, artist: &str, duration_seconds: i64) -> Option<String> {
    let query = format!("{} {}", title, artist);
    let client = blocking_client();

    // Try word-by-word first.
    let mut url = format!(
        "{}musixmatch/lyrics?q={}&t={}&a={}&d={}&type=word",
        BASE_URL,
        urlencode(&query),
        urlencode(title),
        urlencode(artist),
        duration_seconds
    );
    url = url.replace("&d=-1", "");
    if let Some(data) = get_text(&client, &url).and_then(|b| clean_json_lyrics(&b)) {
        return Some(data);
    }

    // Fallback to default.
    let url = format!(
        "{}musixmatch/lyrics?q={}&t={}&a={}&d={}",
        BASE_URL,
        urlencode(&query),
        urlencode(title),
        urlencode(artist),
        duration_seconds
    );
    let url = url.replace("&d=-1", "");
    get_text(&client, &url).and_then(|b| clean_json_lyrics(&b))
}

fn duration_ms_of(item: &Value) -> i64 {
    let primitive = item.get("duration");
    if let Some(value) = primitive.and_then(|v| v.as_i64()) {
        return value;
    }
    // Handle "MM:SS" format.
    if let Some(text) = primitive.and_then(|v| v.as_str()) {
        let parts: Vec<&str> = text.trim().split(':').collect();
        if parts.len() >= 2 {
            let seconds: i64 = parts.last().and_then(|p| p.parse().ok()).unwrap_or(0);
            let minutes: i64 = parts
                .get(parts.len().wrapping_sub(2))
                .and_then(|p| p.parse().ok())
                .unwrap_or(0);
            let hours: i64 = if parts.len() >= 3 {
                parts
                    .get(parts.len() - 3)
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(0)
            } else {
                0
            };
            return (hours * 3600 + minutes * 60 + seconds) * 1000;
        }
    }
    0
}

fn clean_json_lyrics(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let payload: Value = match serde_json::from_str(trimmed) {
        Ok(v) => v,
        Err(_) => return Some(trimmed.to_string()),
    };
    extract_lyrics(&payload)
}

fn extract_lyrics(element: &Value) -> Option<String> {
    match element {
        Value::Null => None,
        Value::Bool(_) | Value::Number(_) => None,
        Value::String(s) => {
            let value = s.trim();
            if value.is_empty() {
                return None;
            }
            if let Ok(nested) = serde_json::from_str::<Value>(value) {
                if !(nested.is_string() || nested.is_number() || nested.is_boolean() || nested.is_null()) {
                    return extract_lyrics(&nested);
                }
            }
            Some(value.to_string())
        }
        Value::Array(items) => {
            let joined: Vec<String> = items.iter().filter_map(extract_lyrics).collect();
            let joined = joined.join("\n");
            let joined = joined.trim().to_string();
            if joined.is_empty() {
                None
            } else {
                Some(joined)
            }
        }
        Value::Object(map) => {
            if is_error_payload(map) {
                return None;
            }
            for key in LYRICS_CONTENT_KEYS {
                if let Some(value) = map.get(key) {
                    if let Some(lyrics) = extract_lyrics(value) {
                        return Some(lyrics);
                    }
                }
            }
            if let Some(Value::Object(metadata)) = map.get("metadata") {
                for key in LYRICS_CONTENT_KEYS {
                    if let Some(value) = metadata.get(key) {
                        if let Some(lyrics) = extract_lyrics(value) {
                            return Some(lyrics);
                        }
                    }
                }
            }
            if let Some(words) = map.get("words") {
                match words {
                    Value::Array(items) => {
                        let joined: Vec<String> = items.iter().filter_map(extract_lyrics).collect();
                        let joined = joined.join(" ").trim().to_string();
                        if joined.is_empty() {
                            None
                        } else {
                            Some(joined)
                        }
                    }
                    _ => extract_lyrics(words),
                }
            } else {
                None
            }
        }
    }
}

fn is_error_payload(map: &serde_json::Map<String, Value>) -> bool {
    if map.get("isError").and_then(|v| v.as_bool()) == Some(true) {
        return true;
    }
    match map.get("error") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.trim().is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
        Some(Value::Number(_)) => true,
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
