// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! LRCLIB lyrics provider port.

use crate::net::{blocking_client, get_json};

const MAX_DURATION_DELTA_SECONDS: i64 = 2;

pub fn get_lyrics(title: &str, artist: &str, duration: i64, album: Option<&str>) -> Option<String> {
    let client = blocking_client();
    let mut url = format!(
        "https://lrclib.net/api/search?track_name={}&artist_name={}",
        urlencode(title),
        urlencode(artist)
    );
    if let Some(album) = album {
        if !album.trim().is_empty() {
            url.push_str(&format!("&album_name={}", urlencode(album)));
        }
    }
    let tracks = get_json(&client, &url)?;

    let usable: Vec<&serde_json::Value> = tracks
        .as_array()?
        .iter()
        .filter(|t| {
            let synced = t.get("syncedLyrics").and_then(|v| v.as_str());
            let plain = t.get("plainLyrics").and_then(|v| v.as_str());
            (synced.map(|s| !s.trim().is_empty()).unwrap_or(false))
                || (plain.map(|s| !s.trim().is_empty()).unwrap_or(false))
        })
        .collect();

    let best = best_matching_for(&usable, duration, title, artist)?;
    preferred_lyrics(best)
}

fn best_matching_for<'a>(
    tracks: &[&'a serde_json::Value],
    duration: i64,
    track_name: &str,
    artist_name: &str,
) -> Option<&'a serde_json::Value> {
    if tracks.is_empty() {
        return None;
    }

    if duration == -1 {
        return find_best_match(tracks, track_name, artist_name);
    }

    let with_synced: Option<&&serde_json::Value> = tracks.iter().find(|t| {
        t.get("syncedLyrics")
            .and_then(|v| v.as_str())
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
    });
    if duration == -1 {
        return with_synced.cloned();
    }

    // minByOrNull duration delta, kept only if within the tolerance.
    let mut best: Option<(i64, &serde_json::Value)> = None;
    for track in tracks {
        let track_duration = track.get("duration").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
        let delta = (track_duration - duration).abs();
        if best.map(|(d, _)| delta < d).unwrap_or(true) {
            best = Some((delta, track));
        }
    }
    let (delta, track) = best?;
    if delta <= MAX_DURATION_DELTA_SECONDS {
        Some(track)
    } else {
        None
    }
}

fn find_best_match<'a>(
    tracks: &[&'a serde_json::Value],
    track_name: &str,
    artist_name: &str,
) -> Option<&'a serde_json::Value> {
    let normalized_track = track_name.trim().to_lowercase();
    let normalized_artist = artist_name.trim().to_lowercase();

    let scored: Vec<(f64, &serde_json::Value)> = tracks
        .iter()
        .map(|track| {
            let t_name = track
                .get("trackName")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let a_name = track
                .get("artistName")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let mut score = (calculate_similarity(&normalized_track, &t_name)
                + calculate_similarity(&normalized_artist, &a_name))
                / 2.0;
            if track.get("syncedLyrics").and_then(|v| v.as_str()).is_some() {
                score += 0.1;
            }
            (score, *track)
        })
        .collect();

    scored
        .iter()
        .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(_, track)| *track)
        .filter(|best| {
            let t_name = best
                .get("trackName")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let a_name = best
                .get("artistName")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_lowercase();
            (calculate_similarity(&normalized_track, &t_name)
                + calculate_similarity(&normalized_artist, &a_name))
                / 2.0
                > 0.6
        })
}

fn preferred_lyrics(track: &serde_json::Value) -> Option<String> {
    let synced = track.get("syncedLyrics").and_then(|v| v.as_str());
    if let Some(lyrics) = synced.filter(|s| !s.trim().is_empty()) {
        return Some(lyrics.to_string());
    }
    let plain = track.get("plainLyrics").and_then(|v| v.as_str());
    plain
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
}

fn calculate_similarity(a: &str, b: &str) -> f64 {
    if a == b {
        return 1.0;
    }
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let contains_score: f64 = if a.contains(b) || b.contains(a) {
        0.8
    } else {
        0.0
    };
    let max_length = a.chars().count().max(b.chars().count());
    let distance = levenshtein_distance(a, b);
    let distance_score = 1.0 - (distance as f64 / max_length as f64);
    contains_score.max(distance_score)
}

fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (len1, len2) = (a.len(), b.len());
    let mut matrix = vec![vec![0usize; len2 + 1]; len1 + 1];
    for (i, row) in matrix.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=len2 {
        matrix[0][j] = j;
    }
    for i in 1..=len1 {
        for j in 1..=len2 {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            matrix[i][j] = (matrix[i - 1][j] + 1)
                .min(matrix[i][j - 1] + 1)
                .min(matrix[i - 1][j - 1] + cost);
        }
    }
    matrix[len1][len2]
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
