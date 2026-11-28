// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Shared data model, a direct port of the Kotlin `model` package.

#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub duration_seconds: i64,
    pub thumbnail_url: Option<String>,
}

impl Track {
    #[allow(dead_code)]
    pub fn duration_ms(&self) -> i64 {
        if self.duration_seconds > 0 {
            self.duration_seconds * 1000
        } else {
            -1
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LyricsSync {
    /// No timing information at all.
    Plain,
    /// One timestamp per line (standard LRC).
    Line,
    /// A timestamp for every word/syllable (enhanced LRC, TTML, QRC).
    Word,
}

#[derive(Clone, Debug)]
pub struct WordTiming {
    pub text: String,
    pub start_ms: i64,
    pub end_ms: i64,
}

#[derive(Clone, Debug)]
pub struct LyricsLine {
    pub start_ms: i64,
    pub end_ms: Option<i64>,
    pub text: String,
    pub words: Vec<WordTiming>,
}

impl LyricsLine {
    /// Text to display, including the whitespace between enhanced-LRC words.
    pub fn display_text(&self) -> String {
        if self.words.is_empty() {
            self.text.clone()
        } else {
            self.words.iter().map(|w| w.text.as_str()).collect()
        }
    }
}

#[derive(Clone, Debug)]
pub struct LyricsDocument {
    pub lines: Vec<LyricsLine>,
    pub sync: LyricsSync,
    pub source: String,
}

impl LyricsDocument {
    pub fn active_line_at(&self, position_ms: i64) -> Option<usize> {
        if self.lines.is_empty() {
            return None;
        }
        let mut low = 0usize;
        let mut high = self.lines.len() - 1;
        while low < high {
            let mid = (low + high + 1) / 2;
            if self.lines[mid].start_ms <= position_ms {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        if self.lines[0].start_ms > position_ms {
            None
        } else {
            Some(low)
        }
    }
}
