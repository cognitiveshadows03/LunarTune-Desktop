// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! SimpMusic lyrics provider port (video-id keyed).

use crate::net::{blocking_client, get_json};

pub fn get_lyrics(video_id: &str, duration: i64) -> Option<String> {
    let client = blocking_client();
    let url = format!("https://api-lyrics.simpmusic.org/v1/{}", video_id);
    let body = get_json(&client, &url)?;
    if body.get("type").and_then(|v| v.as_str()) != Some("success") {
        return None;
    }
    let tracks = body.get("data").and_then(|v| v.as_array())?;
    if tracks.is_empty() {
        return None;
    }

    // minByOrNull duration delta among multiple entries, else the first.
    let best = if duration > 0 && tracks.len() > 1 {
        tracks
            .iter()
            .enumerate()
            .min_by_key(|(_, track)| {
                let d = track.get("durationSeconds").and_then(|v| v.as_i64()).unwrap_or(0);
                (d - duration).abs()
            })
            .map(|(index, _)| index)
            .unwrap_or(0)
    } else {
        0
    };

    let track = &tracks[best];
    let synced = track
        .get("syncedLyrics")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty());
    let plain = track
        .get("plainLyric")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty());
    synced.or(plain).map(str::to_string)
}
