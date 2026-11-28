// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Port of the JVM word-timing decoder: turns TTML/QRC parses into the common
//! lyrics document model, re-attaching separator whitespace to word timings.

use crate::lyrics::qrc;
use crate::lyrics::ttml;
use crate::model::{LyricsDocument, LyricsLine, LyricsSync, WordTiming};

pub fn decode(raw: &str, source: &str) -> Option<LyricsDocument> {
    let text = raw.trim();
    if qrc::is_qrc(text) {
        let lines: Vec<TimedLine> = qrc::parse_qrc(text)
            .into_iter()
            .map(|line| TimedLine {
                start_ms: (line.start_time * 1000.0) as i64,
                end_ms: (line.end_time * 1000.0) as i64,
                text: line.text,
                words: line
                    .words
                    .into_iter()
                    .map(|(text, start, end)| WordTiming {
                        text,
                        start_ms: (start * 1000.0) as i64,
                        end_ms: (end * 1000.0) as i64,
                    })
                    .collect(),
            })
            .collect();
        return build(lines, source);
    }

    let lower = text.to_lowercase();
    if lower.contains("<tt") || text.starts_with("<?xml") {
        let lines: Vec<TimedLine> = ttml::parse_ttml(text)
            .into_iter()
            .map(|line| TimedLine {
                start_ms: (line.start_time * 1000.0) as i64,
                end_ms: (line.end_time * 1000.0) as i64,
                text: line.text,
                words: line
                    .words
                    .into_iter()
                    .map(|(text, start, end)| WordTiming {
                        text,
                        start_ms: (start * 1000.0) as i64,
                        end_ms: (end * 1000.0) as i64,
                    })
                    .collect(),
            })
            .collect();
        return build(lines, source);
    }

    None
}

struct TimedLine {
    start_ms: i64,
    end_ms: i64,
    text: String,
    words: Vec<WordTiming>,
}

impl TimedLine {
    fn aligned_words(&self) -> Vec<WordTiming> {
        align_words(&self.text, &self.words)
    }
}

/// The parsers return trimmed word text while the line text keeps the spaces.
/// Re-attach those separators to the neighbouring word so the word timings
/// cover exactly the displayed string.
fn align_words(full_text: &str, words: &[WordTiming]) -> Vec<WordTiming> {
    if words.is_empty() {
        return Vec::new();
    }
    let mut cursor = 0usize;
    let mut aligned: Vec<WordTiming> = Vec::new();
    for word in words {
        let index = full_text[cursor.min(full_text.len())..]
            .find(&word.text)
            .map(|i| i + cursor);
        let index = match index {
            Some(i) => i,
            None => {
                aligned.push(word.clone());
                continue;
            }
        };
        let gap = &full_text[cursor.min(full_text.len())..index];
        if !gap.is_empty() {
            if aligned.is_empty() {
                aligned.push(WordTiming {
                    text: format!("{}{}", gap, word.text),
                    ..word.clone()
                });
            } else if let Some(previous) = aligned.last_mut() {
                previous.text.push_str(gap);
                aligned.push(word.clone());
            }
        } else {
            aligned.push(word.clone());
        }
        cursor = (index + word.text.len()).min(full_text.len());
    }
    if cursor < full_text.len() && !aligned.is_empty() {
        if let Some(last) = aligned.last_mut() {
            last.text.push_str(&full_text[cursor..]);
        }
    }
    aligned
}

fn build(lines: Vec<TimedLine>, source: &str) -> Option<LyricsDocument> {
    let mut mapped: Vec<LyricsLine> = Vec::new();
    for line in lines {
        if line.text.trim().is_empty() {
            continue;
        }
        let words = line.aligned_words();
        mapped.push(LyricsLine {
            start_ms: line.start_ms,
            end_ms: Some(line.end_ms),
            text: line.text,
            words,
        });
    }
    if mapped.is_empty() {
        return None;
    }
    let sync = if mapped.iter().any(|l| !l.words.is_empty()) {
        LyricsSync::Word
    } else {
        LyricsSync::Line
    };
    Some(LyricsDocument {
        lines: mapped,
        sync,
        source: source.to_string(),
    })
}
