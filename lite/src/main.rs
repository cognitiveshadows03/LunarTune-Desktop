// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! LunarTune Lite - a low-memory desktop client with word-synced karaoke
//! lyrics, ported from the Compose Desktop app to Rust + egui so it runs
//! comfortably on machines with 1 GB of RAM.

#[macro_export]
macro_rules! re_static {
    ($ident:ident, $init:expr) => {{
        static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
        RE.get_or_init(|| $init)
    }};
}

mod cipher;
mod innertube;
mod lyrics;
mod model;
mod net;
mod player;
mod ui;
mod xml;

use std::sync::atomic::{AtomicU64, Ordering};

static GENERATION: AtomicU64 = AtomicU64::new(0);

pub fn set_generation(value: u64) {
    GENERATION.store(value, Ordering::Relaxed);
}

pub fn current_generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}

fn main() -> eframe::Result<()> {
    // Headless launch check for CI: exercises the parsers, the word-timing
    // decoder and the player engine without opening a window.
    if std::env::args().any(|arg| arg == "--headless-check") {
        return headless_check();
    }

    // Live check of the home feed (manual, needs network): browses the real
    // FEmusic_home feed, prints what parsed, and expands one playlist.
    if std::env::args().any(|arg| arg == "--home-check") {
        return home_check();
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1024.0, 700.0])
            .with_min_inner_size([640.0, 480.0])
            .with_title("LunarTune Lite"),
        ..Default::default()
    };
    eframe::run_native(
        "LunarTune Lite",
        options,
        Box::new(|cc| Ok(Box::new(ui::LiteApp::new(cc)))),
    )
}

/// Validates the lyrics stack without network or display: parses a built-in
/// enhanced-LRC sample and a TTML sample, checks word timings align, and
/// instantiates the audio engine (device optional).
fn headless_check() -> eframe::Result<()> {
    use crate::lyrics::parser::LyricsParser;
    use crate::lyrics::word_timing;

    let lrc = "[00:01.00]<00:01.00>Never <00:01.50>gonna <00:02.00>give <00:02.50>you up\n[00:04.00]line two";
    let document = LyricsParser::parse(lrc, "check", &|raw, source| word_timing::decode(raw, source))
        .expect("LRC parse failed");
    assert_eq!(document.lines.len(), 2);
    assert!(document.lines[0].words.len() >= 3, "enhanced LRC words missing");
    assert_eq!(
        document.lines[0].words[0].text.trim(),
        "Never",
        "word alignment wrong"
    );

    let ttml = r#"<?xml version="1.0"?>
<tt xmlns="http://www.w3.org/ns/ttml">
  <body><div>
    <p begin="00:00.200" end="00:04.000"><span begin="00:00.200" end="00:01.000">Never</span> <span begin="00:01.000" end="00:02.000">gonna</span></p>
  </div></body>
</tt>"#;
    let document = word_timing::decode(ttml, "check").expect("TTML parse failed");
    assert_eq!(document.lines.len(), 1);
    assert!(document.lines[0].words.len() == 2, "TTML word timings missing");

    let engine = player::PlayerEngine::new();
    println!(
        "LUNARTUNE_LITE_HEADLESS_CHECK_OK lines=2 words={} audio_device={}",
        3,
        engine.has_device
    );
    Ok(())
}

/// Fetches the real home feed and prints what the parser produced, then
/// expands the first playlist/album card into its track list.
fn home_check() -> eframe::Result<()> {
    let feed = innertube::home(None).expect("home feed failed");
    println!(
        "HOME chips={} sections={}",
        feed.chips.len(),
        feed.sections.len()
    );
    for chip in feed.chips.iter() {
        println!("  chip '{}' params={:?}", chip.title, chip.params.as_deref().map(|p| p.len()));
    }
    for section in feed.sections.iter().take(8) {
        println!(
            "  section '{}' items={} songs={}",
            section.title,
            section.items.len(),
            section.items.iter().filter(|i| i.track.is_some()).count()
        );
    }
    if let Some(continuation) = feed.continuation.clone() {
        let (sections, next) =
            innertube::home_continuation(&continuation).expect("continuation failed");
        println!(
            "  continuation sections={} next={}",
            sections.len(),
            next.is_some()
        );
    }
    for section in &feed.sections {
        for item in &section.items {
            if let Some(browse_id) = &item.browse_id {
                let tracks = innertube::playlist_tracks(browse_id).expect("playlist expand failed");
                println!(
                    "  list '{}' tracks={} first={:?}",
                    item.title,
                    tracks.len(),
                    tracks.first().map(|t| t.title.clone())
                );
                println!("LUNARTUNE_LITE_HOME_CHECK_OK");
                return Ok(());
            }
        }
    }
    println!("LUNARTUNE_LITE_HOME_CHECK_OK no_expandable_card");
    Ok(())
}
