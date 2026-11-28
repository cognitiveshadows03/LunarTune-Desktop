// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Direct client for the BetterLyrics API. The API is cache-first: a cached
//! query is free, an uncached one answers 401 until an API key is issued.
//! The 401 backoff is per endpoint so one uncached endpoint cannot silence
//! the other two.

use crate::net::blocking_client;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const BASE_URL: &str = "https://api.betterlyrics.org/";
const ENDPOINTS: [&str; 3] = ["getLyrics", "kugou/getLyrics", "qq/getLyrics"];
const AUTH_BACKOFF_MS: u64 = 5 * 60 * 1000;

fn blocked_until() -> &'static Mutex<HashMap<String, u64>> {
    static BLOCKED: std::sync::OnceLock<Mutex<HashMap<String, u64>>> =
        std::sync::OnceLock::new();
    BLOCKED.get_or_init(|| Mutex::new(HashMap::new()))
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn fetch_all(title: &str, artist: &str, duration_seconds: i64) -> Vec<String> {
    let clean_title = title.trim();
    let clean_artist = artist.trim();
    if clean_title.is_empty() || clean_artist.is_empty() {
        return Vec::new();
    }
    ENDPOINTS
        .iter()
        .filter_map(|endpoint| fetch(endpoint, clean_title, clean_artist, duration_seconds))
        .collect()
}

fn fetch(endpoint: &str, title: &str, artist: &str, duration_seconds: i64) -> Option<String> {
    {
        let blocked = blocked_until().lock().ok()?;
        if let Some(&until) = blocked.get(endpoint) {
            if until > now_millis() {
                return None;
            }
        }
    }

    let client = blocking_client();
    let mut request = client
        .get(format!("{}{}", BASE_URL, endpoint))
        .query(&[("s", title), ("a", artist)]);
    // Album omitted on purpose - it turns cache hits into misses.
    if duration_seconds > 0 {
        request = request.query(&[("d", duration_seconds.to_string())]);
    }
    let response = request.send().ok()?;
    match response.status().as_u16() {
        401 => {
            if let Ok(mut blocked) = blocked_until().lock() {
                blocked.insert(endpoint.to_string(), now_millis() + AUTH_BACKOFF_MS);
            }
            None
        }
        status if (200..300).contains(&status) => decode(&response.text().ok()?),
        _ => None,
    }
}

/// Unwrap raw TTML/QRC/LRC or a JSON envelope that nests it under a known key.
#[allow(dead_code)]
pub fn decode_payload(body: &str) -> Option<String> {
    decode(body)
}

fn decode(body: &str) -> Option<String> {
    let raw = body.trim_start_matches('\u{FEFF}').trim();
    if is_lyric_payload(raw) {
        return Some(raw.to_string());
    }
    let root: serde_json::Value = serde_json::from_str(raw).ok()?;
    unwrap(&root, 0)
}

fn unwrap(element: &serde_json::Value, depth: usize) -> Option<String> {
    if depth > 2 {
        return None;
    }
    match element {
        serde_json::Value::Object(map) => {
            let payload = ["ttml", "lyrics", "data", "result", "response"]
                .iter()
                .find_map(|key| map.get(*key))?;
            unwrap(payload, depth + 1)
        }
        serde_json::Value::String(content) => {
            let trimmed = content.trim();
            if is_lyric_payload(trimmed) {
                Some(trimmed.to_string())
            } else if let Ok(nested) = serde_json::from_str::<serde_json::Value>(trimmed) {
                // Only follow nested JSON that is not itself a plain string.
                if nested.is_string() {
                    None
                } else {
                    unwrap(&nested, depth + 1)
                }
            } else {
                None
            }
        }
        _ => None,
    }
}

fn is_lyric_payload(text: &str) -> bool {
    let trimmed = text.trim_start();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.starts_with('<') {
        return trimmed.starts_with("<?xml")
            || trimmed.to_lowercase().contains("<tt")
            || trimmed.to_lowercase().contains("qrcinfos");
    }
    trimmed.starts_with('[') && (trimmed.contains(']') || trimmed.contains('('))
}

