// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Port of `LyricsParser`: plain text, standard LRC and enhanced (word-timed) LRC.
//! TTML and QRC are routed through the word-timing decoder.

use crate::model::{LyricsDocument, LyricsLine, LyricsSync, WordTiming};

pub struct LyricsParser;

impl LyricsParser {
    /// Parse a raw lyrics payload. `word_decoder` handles TTML/QRC markup.
    pub fn parse(raw: &str, source: &str, word_decoder: &dyn Fn(&str, &str) -> Option<LyricsDocument>) -> Option<LyricsDocument> {
        let text = raw.trim().trim_start_matches('\u{FEFF}');
        if text.is_empty() {
            return None;
        }

        let looks_like_markup = text.starts_with('<') || text.to_lowercase().contains("qrcinfos");
        if looks_like_markup {
            if let Some(doc) = word_decoder(text, source) {
                return Some(doc);
            }
            // A word-timed document we could not decode is not useful as plain text.
            return None;
        }

        Self::parse_lrc(text, source).or_else(|| Some(Self::plain(text, source)))
    }

    /// Standard LRC plus the `<mm:ss.xx>` enhanced-LRC word tags.
    pub fn parse_lrc(text: &str, source: &str) -> Option<LyricsDocument> {
        let re_tag = crate::re_static!(
            R_TAG,
            regex::Regex::new(r"\[(\d{1,3}):(\d{1,2})(?:[.:](\d{1,3}))?]").unwrap()
        );
        let re_line = crate::re_static!(
            R_LINE,
            regex::Regex::new(r"((?:\[\d{1,3}:\d{1,2}(?:[.:]\d{1,3})?])+)(.*)").unwrap()
        );

        let mut timed: Vec<(i64, String)> = Vec::new();
        for raw_line in text.lines() {
            let trimmed = raw_line.trim();
            let m = match re_line.captures(trimmed) {
                Some(m) => m,
                None => continue,
            };
            let stamps = m.get(1).map(|s| s.as_str()).unwrap_or("");
            let content = m.get(2).map(|s| s.as_str()).unwrap_or("").trim().to_string();
            for tag in re_tag.captures_iter(stamps) {
                let start = stamp(
                    &tag[1],
                    &tag[2],
                    tag.get(3).map(|g| g.as_str()),
                );
                timed.push((start, content.clone()));
            }
        }
        if timed.is_empty() {
            return None;
        }

        timed.sort_by_key(|(start, _)| *start);

        let mut lines: Vec<LyricsLine> = Vec::with_capacity(timed.len());
        for (index, (start, content)) in timed.iter().enumerate() {
            let end = timed
                .get(index + 1)
                .map(|(next, _)| (*next - 1).max(*start))
                .filter(|e| *e >= *start);
            let words = parse_enhanced_words(content, *start, end.unwrap_or(start + 4_000));
            let display = if words.is_empty() {
                strip_tags(content)
            } else {
                words.iter().map(|w| w.text.as_str()).collect()
            };
            if display.trim().is_empty() {
                continue;
            }
            lines.push(LyricsLine {
                start_ms: *start,
                end_ms: end,
                text: display.clone(),
                words,
            });
        }

        if lines.is_empty() {
            return None;
        }
        let sync = if lines.iter().any(|l| !l.words.is_empty()) {
            LyricsSync::Word
        } else {
            LyricsSync::Line
        };
        Some(LyricsDocument {
            lines,
            sync,
            source: source.to_string(),
        })
    }

    pub fn plain(text: &str, source: &str) -> LyricsDocument {
        let lines = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| LyricsLine {
                start_ms: 0,
                end_ms: None,
                text: l.to_string(),
                words: Vec::new(),
            })
            .collect();
        LyricsDocument {
            lines,
            sync: LyricsSync::Plain,
            source: source.to_string(),
        }
    }
}

fn parse_enhanced_words(content: &str, _line_start_ms: i64, line_end_ms: i64) -> Vec<WordTiming> {
    let re_word = crate::re_static!(
        R_WORD,
        regex::Regex::new(r"<(\d{1,3}):(\d{1,2})(?:[.:](\d{1,3}))?>").unwrap()
    );
    let matches: Vec<(i64, usize, usize)> = re_word
        .captures_iter(content)
        .map(|m| {
            let start = stamp(&m[1], &m[2], m.get(3).map(|g| g.as_str()));
            (start, m.get(0).unwrap().start(), m.get(0).unwrap().end())
        })
        .collect();
    if matches.is_empty() {
        return Vec::new();
    }

    let mut words = Vec::new();
    for (index, (start, _m_start, m_end)) in matches.iter().enumerate() {
        let next = matches.get(index + 1);
        let end = next
            .map(|(n, _, _)| *n)
            .unwrap_or_else(|| line_end_ms.max(start + 1));
        let from = *m_end;
        let to = next.map(|(_, s, _)| *s).unwrap_or(content.len());
        if to > from {
            let text = content[from..to].to_string();
            if !text.is_empty() {
                words.push(WordTiming {
                    text,
                    start_ms: *start,
                    end_ms: (*start + 1).max(end),
                });
            }
        }
    }
    words
}

fn strip_tags(content: &str) -> String {
    let re = crate::re_static!(R_ANYTAG, regex::Regex::new(r"<[^>]*>").unwrap());
    re.replace_all(content, "").into_owned()
}

fn stamp(minutes: &str, seconds: &str, fraction: Option<&str>) -> i64 {
    let millis = match fraction.map(|f| f.len()).unwrap_or(0) {
        0 => 0,
        1 => fraction.unwrap().parse::<i64>().unwrap_or(0) * 100,
        2 => fraction.unwrap().parse::<i64>().unwrap_or(0) * 10,
        _ => {
            let mut value = fraction.unwrap().chars().take(3).collect::<String>();
            while value.len() < 3 {
                value.push('0');
            }
            value.parse::<i64>().unwrap_or(0)
        }
    };
    minutes.parse::<i64>().unwrap_or(0) * 60_000
        + seconds.parse::<i64>().unwrap_or(0) * 1_000
        + millis
}
