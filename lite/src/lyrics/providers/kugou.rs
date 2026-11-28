// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! KuGou lyrics provider port: song search, lyric search by hash/keyword and
//! the base64-wrapped LRC/QRC download endpoint.

use crate::net::{blocking_client, dig, get_json};
use base64::Engine;

const PAGE_SIZE: i64 = 8;
const HEAD_CUT_LIMIT: usize = 30;
const DURATION_TOLERANCE: i64 = 8;

pub fn get_lyrics(title: &str, artist: &str, duration: i64) -> Option<String> {
    let keyword = generate_keyword(title, artist);
    let candidate = get_lyrics_candidate(&keyword, duration)?;
    let client = blocking_client();
    let url = format!(
        "https://lyrics.kugou.com/download?fmt=lrc&charset=utf8&client=pc&ver=1&id={}&accesskey={}",
        candidate.id, candidate.accesskey
    );
    let body = match get_json(&client, &url) {
        Some(body) => body,
        None => return None,
    };
    let content = dig(&body, &["content"])?.as_str()?;
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(content)
        .ok()?;
    String::from_utf8(decoded).ok().map(|s| normalize(&s))
}

struct Candidate {
    id: i64,
    accesskey: String,
}

fn get_lyrics_candidate(keyword: &Keyword, duration: i64) -> Option<Candidate> {
    let client = blocking_client();
    let songs = search_songs(&client, keyword);

    for song in songs {
        let song_duration = song.duration;
        if duration == -1 || (song_duration - duration).abs() <= DURATION_TOLERANCE {
            let hash = song.hash.clone();
            if let Some(candidate) = search_lyrics_by_hash(&client, &hash) {
                return Some(candidate);
            }
        }
    }
    search_lyrics_by_keyword(&client, keyword, duration)
}

struct Song {
    hash: String,
    duration: i64,
}

struct Keyword {
    title: String,
    artist: String,
}

fn generate_keyword(title: &str, artist: &str) -> Keyword {
    Keyword {
        title: normalize_title(title),
        artist: normalize_artist(artist),
    }
}

fn search_songs(client: &reqwest::blocking::Client, keyword: &Keyword) -> Vec<Song> {
    let query = format!("{} - {}", keyword.title, keyword.artist);
    let url = format!(
        "https://mobileservice.kugou.com/api/v3/search/song?version=9108&plat=0&pagesize={}&showtype=0&keyword={}",
        PAGE_SIZE,
        urlencode(&query)
    );
    let body = match get_json(client, &url) {
        Some(v) => v,
        None => return Vec::new(),
    };
    let items = dig(&body, &["data", "info"]).and_then(|v| v.as_array());
    match items {
        Some(items) => items
            .iter()
            .map(|item| Song {
                hash: item
                    .get("hash")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                duration: item.get("duration").and_then(|v| v.as_i64()).unwrap_or(0),
            })
            .filter(|song| !song.hash.is_empty())
            .collect(),
        None => Vec::new(),
    }
}

fn search_lyrics_by_hash(client: &reqwest::blocking::Client, hash: &str) -> Option<Candidate> {
    let url = format!(
        "https://lyrics.kugou.com/search?ver=1&man=yes&client=pc&hash={}",
        urlencode(hash)
    );
    parse_candidates(&get_json(client, &url)?).into_iter().next()
}

fn search_lyrics_by_keyword(
    client: &reqwest::blocking::Client,
    keyword: &Keyword,
    duration: i64,
) -> Option<Candidate> {
    let query = format!("{} - {}", keyword.title, keyword.artist);
    let mut url = format!(
        "https://lyrics.kugou.com/search?ver=1&man=yes&client=pc&keyword={}",
        urlencode(&query)
    );
    if duration != -1 {
        url.push_str(&format!("&duration={}", duration * 1000));
    }
    parse_candidates(&get_json(client, &url)?).into_iter().next()
}

fn parse_candidates(body: &serde_json::Value) -> Vec<Candidate> {
    let candidates = body
        .get("candidates")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    candidates
        .iter()
        .filter_map(|c| {
            Some(Candidate {
                id: c.get("id").and_then(|v| v.as_i64())?,
                accesskey: c.get("accesskey").and_then(|v| v.as_str())?.to_string(),
            })
        })
        .collect()
}

fn normalize_title(title: &str) -> String {
    let re_bracket = crate::re_static!(
        KG_PAREN,
        regex::Regex::new(r"\(.*\)").unwrap()
    );
    let re_cjk_full = crate::re_static!(KG_FULL, regex::Regex::new("（.*）").unwrap());
    let re_cjk_l = crate::re_static!(KG_L, regex::Regex::new("「.*」").unwrap());
    let re_cjk_m = crate::re_static!(KG_M, regex::Regex::new("『.*』").unwrap());
    let re_angle = crate::re_static!(KG_ANGLE, regex::Regex::new("<.*>").unwrap());
    let re_book = crate::re_static!(KG_BOOK, regex::Regex::new("《.*》").unwrap());
    let re_angle2 = crate::re_static!(KG_ANGLE2, regex::Regex::new("〈.*〉").unwrap());
    let re_full_angle = crate::re_static!(KG_FULLANGLE, regex::Regex::new("＜.*＞").unwrap());

    let out = re_bracket.replace_all(title, "");
    let out = re_cjk_full.replace_all(&out, "");
    let out = re_cjk_l.replace_all(&out, "");
    let out = re_cjk_m.replace_all(&out, "");
    let out = re_angle.replace_all(&out, "");
    let out = re_book.replace_all(&out, "");
    let out = re_angle2.replace_all(&out, "");
    re_full_angle.replace_all(&out, "").into_owned()
}

fn normalize_artist(artist: &str) -> String {
    let out = artist
        .replace(", ", "、")
        .replace(" & ", "、")
        .replace('.', "")
        .replace('和', "、");
    let re_bracket = crate::re_static!(KG_PAREN, regex::Regex::new(r"\(.*\)").unwrap());
    let re_cjk_full = crate::re_static!(KG_FULL, regex::Regex::new("（.*）").unwrap());
    let out = re_bracket.replace_all(&out, "");
    re_cjk_full.replace_all(&out, "").into_owned()
}

/// Replace HTML entities and drop credit/header/footer junk lines.
fn normalize(raw: &str) -> String {
    let accepted = crate::re_static!(
        KG_ACCEPTED,
        regex::Regex::new(r"^\[(\d\d):(\d\d)\.(\d{2,3})\].*").unwrap()
    );
    let banned = crate::re_static!(
        KG_BANNED,
        regex::Regex::new(r".+].+[:：].+").unwrap()
    );

    let text = raw.replace("&apos;", "'");
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| {
            // Equivalent of Kotlin's `matches` (full-match).
            accepted.captures(line)
                .map(|c| c.get(0).map_or(false, |m| m.as_str() == *line))
                .unwrap_or(false)
        })
        .collect();

    // Remove useless information such as singer, writer, composer, guitar, etc.
    let mut head_cut_line = 0usize;
    let head_upper = HEAD_CUT_LIMIT.min(lines.len().saturating_sub(1));
    for i in (0..=head_upper).rev() {
        if banned.is_match(lines[i]) {
            head_cut_line = i + 1;
            break;
        }
    }
    let filtered: Vec<&str> = lines.iter().skip(head_cut_line).copied().collect();

    let mut tail_cut_line = 0usize;
    if lines.len() >= HEAD_CUT_LIMIT {
        let tail_upper = (lines.len() - HEAD_CUT_LIMIT).min(lines.len() - 1);
        for i in (0..=tail_upper).rev() {
            if banned.is_match(lines[lines.len() - 1 - i]) {
                tail_cut_line = i + 1;
                break;
            }
        }
    }
    let keep = filtered.len().saturating_sub(tail_cut_line);
    let final_lines: Vec<&str> = filtered.into_iter().take(keep).collect();

    final_lines.join("\n")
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
