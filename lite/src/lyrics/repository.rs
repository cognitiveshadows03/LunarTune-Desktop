// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Ordered provider chain, mirroring the desktop repository: every provider
//! is tried in turn until one returns a parseable document.

use crate::lyrics::parser::LyricsParser;
use crate::lyrics::word_timing;
use crate::model::{LyricsDocument, Track};
use crate::lyrics::providers::{betterlyrics, kugou, lrclib, paxsenix, simpmusic, unison, youlyplus};

pub fn load(track: &Track) -> Option<LyricsDocument> {
    let title = track.title.trim();
    let artist = track.artist.trim();
    let duration = track.duration_seconds;
    let album = track.album.as_deref();

    let chains: [(&str, Box<dyn Fn() -> Vec<String>>); 7] = [
        (
            "BetterLyrics",
            Box::new(|| betterlyrics::fetch_all(title, artist, duration)),
        ),
        (
            "LrcLib",
            Box::new(|| {
                lrclib::get_lyrics(title, artist, duration, album)
                    .into_iter()
                    .collect()
            }),
        ),
        (
            "KuGou",
            Box::new(|| kugou::get_lyrics(title, artist, duration).into_iter().collect()),
        ),
        (
            "Unison",
            Box::new(|| {
                unison::get_lyrics(Some(&track.id), title, artist, album, duration)
                    .into_iter()
                    .collect()
            }),
        ),
        (
            "SimpMusic",
            Box::new(|| simpmusic::get_lyrics(&track.id, duration).into_iter().collect()),
        ),
        (
            "Paxsenix",
            Box::new(|| paxsenix::get_lyrics(title, artist, duration).into_iter().collect()),
        ),
        (
            "YouLyPlus",
            Box::new(|| {
                youlyplus::get_lyrics(title, artist, album, duration)
                    .into_iter()
                    .collect()
            }),
        ),
    ];

    for (name, fetch) in chains {
        for payload in fetch() {
            if let Some(document) = LyricsParser::parse(&payload, name, &|raw, source| {
                word_timing::decode(raw, source)
            }) {
                if !document.lines.is_empty() {
                    return Some(document);
                }
            }
        }
    }
    None
}
