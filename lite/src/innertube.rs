// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Minimal InnerTube client port: anonymous visitor data, song search and
//! audio stream resolution. Uses the same client profiles and request shape
//! as the shared Kotlin client.

use crate::cipher;
use crate::model::Track;
use crate::net::blocking_client;
use serde_json::{json, Value};
use std::sync::OnceLock;

const FILTER_SONG: &str = "EgWKAQIIAWoKEAkQBRAKEAMQBA==";

pub struct ClientProfile {
    pub client_name: &'static str,
    pub client_version: &'static str,
    pub client_id: &'static str,
    pub user_agent: &'static str,
    pub os_name: Option<&'static str>,
    pub os_version: Option<&'static str>,
    pub device_make: Option<&'static str>,
    pub device_model: Option<&'static str>,
    pub android_sdk_version: Option<&'static str>,
}

static WEB_REMIX: ClientProfile = ClientProfile {
    client_name: "WEB_REMIX",
    client_version: "1.20260707.12.00",
    client_id: "67",
    user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:140.0) Gecko/20100101 Firefox/140.0",
    os_name: None,
    os_version: None,
    device_make: None,
    device_model: None,
    android_sdk_version: None,
};

static VISIONOS: ClientProfile = ClientProfile {
    client_name: "VISIONOS",
    client_version: "0.1",
    client_id: "101",
    user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15",
    os_name: Some("visionOS"),
    os_version: Some("1.3.21O771"),
    device_make: Some("Apple"),
    device_model: Some("RealityDevice14,1"),
    android_sdk_version: None,
};

static ANDROID_VR_1_65_10: ClientProfile = ClientProfile {
    client_name: "ANDROID_VR",
    client_version: "1.65.10",
    client_id: "28",
    user_agent: "com.google.android.apps.youtube.vr.oculus/1.65.10 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip",
    os_name: Some("Android"),
    os_version: Some("12L"),
    device_make: Some("Oculus"),
    device_model: Some("Quest 3"),
    android_sdk_version: Some("32"),
};

static ANDROID_VR_1_43_32: ClientProfile = ClientProfile {
    client_name: "ANDROID_VR",
    client_version: "1.43.32",
    client_id: "28",
    user_agent: "com.google.android.apps.youtube.vr.oculus/1.43.32 (Linux; U; Android 12; en_US; Quest 3; Build/SQ3A.220605.009.A1; Cronet/107.0.5284.2)",
    os_name: Some("Android"),
    os_version: Some("12"),
    device_make: Some("Oculus"),
    device_model: Some("Quest 3"),
    android_sdk_version: Some("32"),
};

static IOS: ClientProfile = ClientProfile {
    client_name: "IOS",
    client_version: "21.26.4",
    client_id: "5",
    user_agent: "com.google.ios.youtube/21.26.4 (iPhone16,2; U; CPU iOS 18_3_2;)",
    os_name: Some("iPhone"),
    os_version: Some("18.3.2.22D82"),
    device_make: None,
    device_model: None,
    android_sdk_version: None,
};

/// Clients that need neither login nor web PoTokens - same filter as the
/// desktop stream resolver.
static PLAYBACK_CLIENTS: [&'static ClientProfile; 4] = [
    &VISIONOS,
    &ANDROID_VR_1_65_10,
    &ANDROID_VR_1_43_32,
    &IOS,
];

fn playback_clients() -> &'static [&'static ClientProfile] {
    &PLAYBACK_CLIENTS
}

fn visitor_data() -> &'static Option<String> {
    static VISITOR: OnceLock<Option<String>> = OnceLock::new();
    VISITOR.get_or_init(fetch_visitor_data)
}

fn fetch_visitor_data() -> Option<String> {
    let client = blocking_client();
    if let Ok(response) = client.get("https://music.youtube.com/sw.js/data").send() {
        if response.status().is_success() {
            if let Ok(body) = response.text() {
                let trimmed = body.strip_prefix(")]}'").map(str::to_string).unwrap_or(body);
                if let Ok(root) = serde_json::from_str::<Value>(trimmed.trim()) {
                    if let Some(outer) = root.get(0).and_then(|v| v.get(2)).and_then(|v| v.as_array()) {
                        for candidate in outer {
                            if let Some(text) = candidate.as_str() {
                                if text.starts_with("Cgt") || text.starts_with("Cgs") {
                                    return Some(text.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Fallback: any InnerTube response carries a visitorData in its
    // responseContext. A minimal browse works even when sw.js/data is
    // redirected (e.g. regional consent pages).
    let body = json!({
        "context": context_for(&WEB_REMIX, false),
        "browseId": "FEmusic_home",
    });
    let response = client
        .post("https://music.youtube.com/youtubei/v1/browse?prettyPrint=false")
        .header("Content-Type", "application/json")
        .header("X-Goog-Api-Format-Version", "1")
        .header("X-YouTube-Client-Name", WEB_REMIX.client_id)
        .header("X-YouTube-Client-Version", WEB_REMIX.client_version)
        .header("X-Origin", "https://music.youtube.com")
        .header("Referer", "https://music.youtube.com/")
        .header("User-Agent", WEB_REMIX.user_agent)
        .json(&body)
        .send()
        .ok()?;
    response
        .json::<Value>()
        .ok()
        .and_then(|value| {
            value
                .pointer("/responseContext/visitorData")
                .and_then(|v| v.as_str())
                .map(str::to_string)
        })
}

fn context_for(profile: &ClientProfile, with_visitor_data: bool) -> Value {
    let mut client = json!({
        "clientName": profile.client_name,
        "clientVersion": profile.client_version,
        "gl": "US",
        "hl": "en",
    });
    let map = client.as_object_mut().unwrap();
    if let Some(os_name) = profile.os_name {
        map.insert("osName".into(), json!(os_name));
    }
    if let Some(os_version) = profile.os_version {
        map.insert("osVersion".into(), json!(os_version));
    }
    if let Some(device_make) = profile.device_make {
        map.insert("deviceMake".into(), json!(device_make));
    }
    if let Some(device_model) = profile.device_model {
        map.insert("deviceModel".into(), json!(device_model));
    }
    if let Some(sdk) = profile.android_sdk_version {
        map.insert("androidSdkVersion".into(), json!(sdk));
    }
    let visitor = if with_visitor_data {
        visitor_data().clone()
    } else {
        None
    };
    map.insert(
        "visitorData".into(),
        visitor.map(|v| json!(v)).unwrap_or(Value::Null),
    );
    json!({ "client": client })
}

fn request(
    profile: &ClientProfile,
    api_path: &str,
    body: &Value,
    with_visitor_header: bool,
) -> Option<Value> {
    let origin = if profile.client_name == "MWEB" {
        "https://m.youtube.com"
    } else if profile.client_name == "WEB_REMIX" {
        "https://music.youtube.com"
    } else {
        "https://www.youtube.com"
    };
    let referer = if profile.client_name == "WEB_REMIX" {
        "https://music.youtube.com/"
    } else if profile.client_name == "MWEB" {
        "https://m.youtube.com/"
    } else {
        "https://www.youtube.com/"
    };

    let client = blocking_client();
    let mut request = client
        .post(format!("{}/youtubei/v1/{}?prettyPrint=false", origin, api_path))
        .header("Content-Type", "application/json")
        .header("X-Goog-Api-Format-Version", "1")
        .header("X-YouTube-Client-Name", profile.client_id)
        .header("X-YouTube-Client-Version", profile.client_version)
        .header("X-Origin", origin)
        .header("Referer", referer)
        .header("User-Agent", profile.user_agent)
        .json(body);
    if with_visitor_header {
        if let Some(visitor) = visitor_data() {
            request = request.header("X-Goog-Visitor-Id", visitor);
        }
    }
    let response = request.send().ok()?;
    if !response.status().is_success() {
        return None;
    }
    response.json().ok()
}

/// Song search through the music catalog.
pub fn search(query: &str) -> Result<Vec<Track>, String> {
    let body = json!({
        "context": context_for(&WEB_REMIX, false),
        "query": query,
        "params": FILTER_SONG,
    });
    let response = request(&WEB_REMIX, "search", &body, false).ok_or("search request failed")?;
    Ok(parse_search_results(&response))
}

/// Parse the song rows of a search response, deduplicating by video id.
fn parse_search_results(response: &Value) -> Vec<Track> {
    let mut tracks = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for renderer in collect_search_renderers(response) {
        if let Some(track) = track_from_renderer(renderer) {
            if seen.insert(track.id.clone()) {
                tracks.push(track);
            }
        }
    }
    tracks
}

/// Turn one `musicResponsiveListItemRenderer` row into a Track.
/// Returns `None` when the row carries no watchable video id.
pub(crate) fn track_from_renderer(renderer: &Value) -> Option<Track> {
    let video_id = renderer
        .get("playlistItemData")
        .and_then(|v| v.get("videoId"))
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .or_else(|| find_watch_video_id(renderer).map(str::to_string))?;
    if video_id.is_empty() {
        return None;
    }

    let title = first_run_text(renderer.get("title").or_else(|| first_flex_column(renderer)))
        .unwrap_or("Unknown title")
        .to_string();

    let flex_runs = runs_of_column(renderer, 0);
    let artists: Vec<String> = flex_runs
        .iter()
        .enumerate()
        .filter(|(index, _)| *index > 0)
        .filter_map(|(_, run)| {
            let text = run.get("text").and_then(|v| v.as_str()).unwrap_or("");
            let separator = text.trim() == "\u{2022}" || text.trim() == "&" || text.trim() == ",";
            if text.trim().is_empty() || separator {
                return None;
            }
            Some(text.trim().to_string())
        })
        .collect();

    let album = runs_of_column(renderer, 1)
        .iter()
        .filter_map(|run| {
            let browse_id = run
                .get("navigationEndpoint")
                .and_then(|nav| nav.get("browseEndpoint"))
                .and_then(|browse| browse.get("browseId"))
                .and_then(|v| v.as_str())?;
            if browse_id.starts_with("MPREB") {
                run.get("text").and_then(|v| v.as_str()).map(str::to_string)
            } else {
                None
            }
        })
        .next();

    let duration_text = runs_of_column(renderer, 1)
        .iter()
        .filter_map(|run| run.get("text").and_then(|v| v.as_str()))
        .find(|text| {
            let re = crate::re_static!(
                YT_DURATION,
                regex::Regex::new(r"^(\d+:)?\d+:\d+$").unwrap()
            );
            re.is_match(text.trim())
        })
        .map(str::to_string);

    let thumbnail = renderer
        .get("thumbnail")
        .and_then(|t| t.get("musicThumbnailRenderer"))
        .and_then(|t| t.get("thumbnail"))
        .and_then(|t| t.get("thumbnails"))
        .and_then(|t| t.as_array())
        .and_then(|items| items.last())
        .and_then(|item| item.get("url"))
        .and_then(|v| v.as_str())
        .map(str::to_string);

    Some(Track {
        id: video_id,
        title,
        artist: if artists.is_empty() {
            "Unknown artist".to_string()
        } else {
            artists.join(", ")
        },
        album,
        duration_seconds: duration_text
            .map(|t| parse_duration_seconds(&t))
            .unwrap_or(-1),
        thumbnail_url: thumbnail,
    })
}

fn collect_search_renderers(response: &Value) -> Vec<&Value> {
    // Walk the shelf/item renderers and gather every song-row renderer.
    let mut renderers = Vec::new();
    let shelves = [
        response
            .pointer("/contents/tabbedSearchResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents"),
    ];
    for shelf in shelves.iter().filter_map(|s| *s).filter_map(|v| v.as_array()) {
        for content in shelf {
            if let Some(shelf_renderer) = content.get("musicShelfRenderer") {
                if let Some(contents) = shelf_renderer.get("contents").and_then(|v| v.as_array()) {
                    for item in contents {
                        if let Some(renderer) = item.get("musicResponsiveListItemRenderer") {
                            renderers.push(renderer);
                        }
                    }
                }
            }
            if let Some(section) = content.get("itemSectionRenderer") {
                if let Some(contents) = section.get("contents").and_then(|v| v.as_array()) {
                    for item in contents {
                        if let Some(shelf_renderer) = item.get("musicShelfRenderer") {
                            if let Some(items) =
                                shelf_renderer.get("contents").and_then(|v| v.as_array())
                            {
                                for inner in items {
                                    if let Some(renderer) =
                                        inner.get("musicResponsiveListItemRenderer")
                                    {
                                        renderers.push(renderer);
                                    }
                                }
                            }
                        }
                        if let Some(renderer) = item.get("musicResponsiveListItemRenderer") {
                            renderers.push(renderer);
                        }
                    }
                }
            }
        }
    }
    renderers
}

fn first_flex_column(renderer: &Value) -> Option<&Value> {
    renderer
        .get("flexColumns")
        .and_then(|v| v.as_array())
        .and_then(|items| items.first())
        .and_then(|col| col.get("musicResponsiveListItemFlexColumnRenderer"))
        .and_then(|col| col.get("text"))
}

fn first_run_text(text_container: Option<&Value>) -> Option<&str> {
    text_container?
        .get("runs")
        .and_then(|v| v.as_array())
        .and_then(|runs| runs.first())
        .and_then(|run| run.get("text"))
        .and_then(|v| v.as_str())
}

fn runs_of_column(renderer: &Value, column: usize) -> Vec<&Value> {
    renderer
        .get(if column == 0 { "flexColumns" } else { "fixedColumns" })
        .or_else(|| renderer.get("flexColumns"))
        .and_then(|v| v.as_array())
        .and_then(|items| items.get(column))
        .and_then(|col| col.get("musicResponsiveListItemFlexColumnRenderer"))
        .and_then(|col| col.get("text"))
        .and_then(|text| text.get("runs"))
        .and_then(|runs| runs.as_array())
        .map(|runs| runs.iter().collect())
        .unwrap_or_default()
}

fn find_watch_video_id(renderer: &Value) -> Option<&str> {
    // First watchEndpoint videoId found anywhere in the flex columns.
    for column in 0..2 {
        for run in runs_of_column(renderer, column) {
            if let Some(video_id) = run
                .get("navigationEndpoint")
                .and_then(|nav| nav.get("watchEndpoint"))
                .and_then(|w| w.get("videoId"))
                .and_then(|v| v.as_str())
            {
                return Some(video_id);
            }
        }
    }
    None
}

fn parse_duration_seconds(text: &str) -> i64 {
    let parts: Vec<i64> = text
        .trim()
        .split(':')
        .map(|p| p.parse::<i64>().unwrap_or(0))
        .collect();
    match parts.len() {
        2 => parts[0] * 60 + parts[1],
        3 => parts[0] * 3600 + parts[1] * 60 + parts[2],
        _ => -1,
    }
}

pub struct ResolvedStream {
    pub url: String,
    pub user_agent: String,
    pub duration_ms: i64,
}

/// Resolve a directly playable audio URL for a video id, trying each
/// playback client in turn. Format preference: AAC in MP4 (widest decoder
/// support) first, then highest bitrate.
pub fn resolve_stream(video_id: &str) -> Result<ResolvedStream, String> {
    let mut failures: Vec<String> = Vec::new();

    for profile in playback_clients() {
        let body = json!({
            "context": context_for(profile, true),
            "videoId": video_id,
        });
        let response = match request(profile, "player", &body, true) {
            Some(r) => r,
            None => {
                failures.push(format!("{}: request failed", profile.client_name));
                continue;
            }
        };

        let status = response
            .pointer("/playabilityStatus/status")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if status != "OK" {
            let reason = response
                .pointer("/playabilityStatus/reason")
                .and_then(|v| v.as_str())
                .unwrap_or(status);
            failures.push(format!("{}: {}", profile.client_name, reason));
            continue;
        }

        let duration_ms = response
            .pointer("/videoDetails/lengthSeconds")
            .and_then(|v| v.as_str())
            .and_then(|v| v.parse::<i64>().ok())
            .map(|s| s * 1000)
            .unwrap_or(-1);

        let formats = response
            .pointer("/streamingData/adaptiveFormats")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let mut audio_formats: Vec<&Value> = formats
            .iter()
            .filter(|format| {
                let mime = format
                    .get("mimeType")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let is_audio = mime.starts_with("audio/") || format.get("audioQuality").is_some();
                let has_url = format.get("url").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false)
                    || format.get("signatureCipher").is_some()
                    || format.get("cipher").is_some();
                is_audio && has_url
            })
            .collect();
        audio_formats.sort_by(|a, b| {
            let is_mp4 = |f: &Value| {
                f.get("mimeType")
                    .and_then(|v| v.as_str())
                    .map(|m| m.contains("mp4"))
                    .unwrap_or(false)
            };
            is_mp4(b)
                .cmp(&is_mp4(a))
                .then(
                    b.get("bitrate")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(0.0)
                        .partial_cmp(
                            &a.get("bitrate").and_then(|v| v.as_f64()).unwrap_or(0.0),
                        )
                        .unwrap_or(std::cmp::Ordering::Equal),
                )
        });

        for format in audio_formats.iter().take(4) {
            if let Some(url) = stream_url_for_format(format) {
                return Ok(ResolvedStream {
                    url,
                    user_agent: profile.user_agent.to_string(),
                    duration_ms,
                });
            }
        }
        failures.push(format!("{}: no playable audio format", profile.client_name));
    }

    Err(format!(
        "Could not resolve an audio stream ({})",
        failures.join("; ")
    ))
}

fn stream_url_for_format(format: &Value) -> Option<String> {
    if let Some(direct) = format.get("url").and_then(|v| v.as_str()) {
        if !direct.is_empty() {
            return cipher::deobfuscate_url(direct);
        }
    }
    let cipher_string = format
        .get("signatureCipher")
        .or_else(|| format.get("cipher"))
        .and_then(|v| v.as_str())?;
    cipher::resolve_cipher_url(cipher_string)
}

// ---------------------------------------------------------------------------
// Home feed: the real YouTube Music catalog, browsed through the same
// FEmusic_home endpoint and renderer shapes as the shared Kotlin client.
// ---------------------------------------------------------------------------

/// One of the category chips above the home feed ("For you", "New releases"…).
#[derive(Clone)]
pub struct HomeChip {
    pub title: String,
    /// `params` of the chip's browse endpoint. `None` reloads the default
    /// feed (the currently selected chip only carries a deselect command).
    pub params: Option<String>,
}

/// One card in a home shelf: a playable song, or a playlist/album that can
/// be expanded into a track list.
#[derive(Clone)]
pub struct HomeItem {
    pub title: String,
    pub subtitle: String,
    pub thumbnail_url: Option<String>,
    /// Set when the card is a song.
    pub track: Option<Track>,
    /// Set when the card is a playlist or album; browse id to expand it.
    pub browse_id: Option<String>,
}

#[derive(Clone)]
pub struct HomeSection {
    pub title: String,
    pub strapline: Option<String>,
    pub items: Vec<HomeItem>,
}

#[derive(Clone)]
pub struct HomeFeed {
    pub chips: Vec<HomeChip>,
    pub sections: Vec<HomeSection>,
    pub continuation: Option<String>,
}

/// Fetch the YouTube Music home feed. `params` selects a chip filter;
/// `None` gives the default feed.
pub fn home(params: Option<&str>) -> Result<HomeFeed, String> {
    let mut body = json!({
        "context": context_for(&WEB_REMIX, true),
        "browseId": "FEmusic_home",
    });
    if let Some(params) = params {
        body.as_object_mut()
            .unwrap()
            .insert("params".into(), json!(params));
    }
    let response = request(&WEB_REMIX, "browse", &body, false).ok_or("home request failed")?;

    let section_list = response
        .pointer("/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer")
        .ok_or("home: no section list")?;

    let chips = section_list
        .pointer("/header/chipCloudRenderer/chips")
        .and_then(|v| v.as_array())
        .map(|chips| chips.iter().filter_map(parse_home_chip).collect())
        .unwrap_or_default();

    let sections = section_list
        .get("contents")
        .and_then(|v| v.as_array())
        .map(|contents| contents.iter().filter_map(parse_home_section).collect())
        .unwrap_or_default();

    let continuation = section_list
        .pointer("/continuations/0/nextContinuationData/continuation")
        .and_then(|v| v.as_str())
        .map(str::to_string);

    Ok(HomeFeed { chips, sections, continuation })
}

/// Load the next page of the home feed.
pub fn home_continuation(continuation: &str) -> Result<(Vec<HomeSection>, Option<String>), String> {
    // The section continuation only answers with its contents when the
    // visitor data is part of the request context.
    let body = json!({
        "context": context_for(&WEB_REMIX, true),
        "continuation": continuation,
    });
    let response =
        request(&WEB_REMIX, "browse", &body, false).ok_or("home continuation request failed")?;
    let continuation_contents = response
        .pointer("/continuationContents/sectionListContinuation")
        .ok_or("home continuation: no contents")?;
    let sections = continuation_contents
        .get("contents")
        .and_then(|v| v.as_array())
        .map(|contents| contents.iter().filter_map(parse_home_section).collect())
        .unwrap_or_default();
    let next = continuation_contents
        .pointer("/continuations/0/nextContinuationData/continuation")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    Ok((sections, next))
}

/// Expand a playlist or album browse id (from a home card) into its songs.
pub fn playlist_tracks(browse_id: &str) -> Result<Vec<Track>, String> {
    let body = json!({
        "context": context_for(&WEB_REMIX, true),
        "browseId": browse_id,
    });
    let response = request(&WEB_REMIX, "browse", &body, false).ok_or("playlist request failed")?;

    // Playlist/album pages come in two layouts: single-column browse tabs, or
    // the two-column page with the tracks in `secondaryContents`. Collect the
    // first track shelf found in either.
    let mut renderers: Vec<&Value> = Vec::new();
    let roots = [
        response.pointer("/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents"),
        response.pointer("/contents/twoColumnBrowseResultsRenderer/secondaryContents/sectionListRenderer/contents"),
        response.pointer("/contents/twoColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents"),
    ];
    for root in roots.into_iter().flatten() {
        if let Some(contents) = root.as_array().map(|items| items.iter().collect::<Vec<&Value>>()) {
            collect_shelf_rows(&contents, &mut renderers);
        }
    }
    if renderers.is_empty() {
        // Fallback: bounded walk for the first track shelf anywhere.
        collect_shelf_rows_deep(&response, &mut renderers);
    }

    let mut tracks = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for renderer in renderers {
        if let Some(track) = track_from_renderer(renderer) {
            if seen.insert(track.id.clone()) {
                tracks.push(track);
            }
        }
    }
    if tracks.is_empty() {
        return Err("no tracks in this list".to_string());
    }
    Ok(tracks)
}

fn collect_shelf_rows<'a>(contents: &[&'a Value], renderers: &mut Vec<&'a Value>) {
    for content in contents {
        for key in ["musicPlaylistShelfRenderer", "musicShelfRenderer"] {
            if let Some(rows) = content
                .get(key)
                .and_then(|shelf| shelf.get("contents"))
                .and_then(|v| v.as_array())
            {
                for row in rows {
                    if let Some(renderer) = row.get("musicResponsiveListItemRenderer") {
                        renderers.push(renderer);
                    }
                }
            }
        }
    }
}

/// Recursively look for the first playlist/album track shelf in the tree.
fn collect_shelf_rows_deep<'a>(node: &'a Value, renderers: &mut Vec<&'a Value>) -> bool {
    match node {
        Value::Object(map) => {
            for key in ["musicPlaylistShelfRenderer", "musicShelfRenderer"] {
                if let Some(shelf) = map.get(key) {
                    if let Some(rows) =
                        shelf.get("contents").and_then(|v| v.as_array())
                    {
                        for row in rows {
                            if let Some(renderer) =
                                row.get("musicResponsiveListItemRenderer")
                            {
                                renderers.push(renderer);
                            }
                        }
                        return true;
                    }
                }
            }
            for value in map.values() {
                if collect_shelf_rows_deep(value, renderers) {
                    return true;
                }
            }
            false
        }
        Value::Array(items) => {
            for item in items {
                if collect_shelf_rows_deep(item, renderers) {
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}

fn parse_home_chip(chip: &Value) -> Option<HomeChip> {
    let renderer = chip.get("chipCloudChipRenderer")?;
    let title = first_run_text(renderer.get("text"))?.to_string();
    // The active chip navigates nowhere; it only carries a deselect command
    // that reloads the default feed.
    let params = renderer
        .pointer("/navigationEndpoint/browseEndpoint/params")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    Some(HomeChip { title, params })
}

fn parse_home_section(content: &Value) -> Option<HomeSection> {
    let shelf = content.get("musicCarouselShelfRenderer")?;
    let header = shelf
        .pointer("/header/musicCarouselShelfBasicHeaderRenderer");
    let title = first_run_text(header.and_then(|h| h.get("title")))?.to_string();
    let strapline = header
        .and_then(|h| first_run_text(h.get("strapline")))
        .map(str::to_string);
    let items = shelf
        .get("contents")
        .and_then(|v| v.as_array())?
        .iter()
        .filter_map(|item| {
            if let Some(two_row) = item.get("musicTwoRowItemRenderer") {
                parse_two_row_item(two_row)
            } else {
                item.get("musicResponsiveListItemRenderer")
                    .and_then(track_from_renderer)
                    .map(home_item_from_track)
            }
        })
        .collect::<Vec<_>>();
    if items.is_empty() {
        return None;
    }
    Some(HomeSection { title, strapline, items })
}

/// Classify a `musicTwoRowItemRenderer` the same way the Kotlin client does:
/// a watch endpoint makes it a song, otherwise the browse page type decides
/// between playlist, album (both expandable) and everything else (skipped).
fn parse_two_row_item(renderer: &Value) -> Option<HomeItem> {
    let title = first_run_text(renderer.get("title"))?.to_string();
    let subtitle_runs: Vec<&str> = renderer
        .pointer("/subtitle/runs")
        .and_then(|v| v.as_array())
        .map(|runs| {
            runs.iter()
                .filter_map(|run| run.get("text").and_then(|v| v.as_str()))
                .collect()
        })
        .unwrap_or_default();
    let subtitle = subtitle_runs.join("");
    let thumbnail_url = renderer
        .pointer("/thumbnailRenderer/musicThumbnailRenderer/thumbnail/thumbnails")
        .and_then(|v| v.as_array())
        .and_then(|items| items.last())
        .and_then(|item| item.get("url"))
        .and_then(|v| v.as_str())
        .map(str::to_string);

    let navigation = renderer.get("navigationEndpoint")?;

    // Song: watch endpoint, like `isSong` in the Kotlin model.
    if let Some(video_id) = navigation
        .pointer("/watchEndpoint/videoId")
        .and_then(|v| v.as_str())
    {
        if !video_id.is_empty() {
            let artists: Vec<&str> = subtitle_runs
                .iter()
                .filter(|text| {
                    let text = text.trim();
                    !text.is_empty() && text != "\u{2022}" && text != "&"
                })
                .copied()
                .collect();
            let duration = subtitle_runs.iter().find_map(|text| {
                let re = crate::re_static!(
                    YT_DURATION_HOME,
                    regex::Regex::new(r"^(\d+:)?\d+:\d+$").unwrap()
                );
                if re.is_match(text.trim()) {
                    Some(parse_duration_seconds(text))
                } else {
                    None
                }
            });
            let track = Track {
                id: video_id.to_string(),
                title: title.clone(),
                artist: if artists.is_empty() {
                    "Unknown artist".to_string()
                } else {
                    artists.join(", ")
                },
                album: None,
                duration_seconds: duration.unwrap_or(-1),
                thumbnail_url: thumbnail_url.clone(),
            };
            return Some(home_item_from_track(track));
        }
    }

    // Playlist or album: expandable through the browse id.
    let browse_id = navigation
        .pointer("/browseEndpoint/browseId")
        .and_then(|v| v.as_str())?;
    let page_type = navigation
        .pointer("/browseEndpoint/browseEndpointContextSupportedConfigs/browseEndpointContextMusicConfig/pageType")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let expandable = matches!(
        page_type,
        "MUSIC_PAGE_TYPE_PLAYLIST" | "MUSIC_PAGE_TYPE_ALBUM" | "MUSIC_PAGE_TYPE_AUDIOBOOK"
    );
    if !expandable {
        return None; // artists and other pages are skipped
    }
    Some(HomeItem {
        title,
        subtitle,
        thumbnail_url,
        track: None,
        browse_id: Some(browse_id.to_string()),
    })
}

fn home_item_from_track(track: Track) -> HomeItem {
    let subtitle = if track.duration_seconds > 0 {
        format!("{} \u{2022} {}", track.artist, format_track_clock(track.duration_seconds))
    } else {
        track.artist.clone()
    };
    let thumbnail_url = track.thumbnail_url.clone();
    let title = track.title.clone();
    HomeItem {
        title,
        subtitle,
        thumbnail_url,
        track: Some(track),
        browse_id: None,
    }
}

fn format_track_clock(seconds: i64) -> String {
    let seconds = seconds.max(0);
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
