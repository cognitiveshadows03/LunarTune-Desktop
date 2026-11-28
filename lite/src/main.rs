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
