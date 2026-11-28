// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Port of the shared QRC parser (KuGou-style word-timed lyrics).

pub struct QrcLine {
    pub text: String,
    pub start_time: f64,
    pub end_time: f64,
    pub words: Vec<(String, f64, f64)>,
}

#[derive(Clone)]
struct TimedWord {
    text: String,
    start_time_ms: i64,
    duration_ms: i64,
}

#[derive(Clone)]
struct MutableParsedLine {
    text: String,
    start_time_ms: i64,
    duration_ms: i64,
    words: Vec<TimedWord>,
}

struct TrackMetadata {
    title: Option<String>,
    artist: Option<String>,
}

struct AgentContext {
    aliases: std::collections::HashMap<String, String>,
    next_voice_id: i64,
    current_singer: Option<String>,
}

impl AgentContext {
    fn new() -> Self {
        AgentContext {
            aliases: Default::default(),
            next_voice_id: 1,
            current_singer: None,
        }
    }
}

const METADATA_PREFIXES: &[&str] = &[
    "词", "作词", "曲", "作曲", "编曲", "和声", "混音", "吉他", "制作人", "演唱", "原唱", "翻唱",
    "后期", "和音", "录音", "策划", "伴奏", "美工", "海报", "旁白", "writtenby", "producedby",
    "composedby", "arrangedby", "mixing", "mastering", "vocal", "vocals", "guitar", "bass",
    "drums", "producer", "lyricist", "composer", "arranger", "lyricsby",
];

fn full_match<'t>(pattern: &regex::Regex, text: &'t str) -> Option<regex::Captures<'t>> {
    pattern
        .captures(text)
        .filter(|c| c.get(0).map_or(false, |m| m.as_str() == text))
}

fn re_line() -> &'static regex::Regex {
    crate::re_static!(QRC_LINE, regex::Regex::new(r"^\[(\d{1,8}),(\d{1,8})](.*)$").unwrap())
}

fn re_word() -> &'static regex::Regex {
    crate::re_static!(
        QRC_WORD,
        regex::Regex::new(r"(.*?)\((\d{1,8}),(\d{1,8})(?:,\d{1,8})?\)").unwrap()
    )
}

fn re_meta() -> &'static regex::Regex {
    crate::re_static!(QRC_META, regex::Regex::new(r"^\[([A-Za-z]+):(.*)\]$").unwrap())
}

fn re_content_attr() -> &'static regex::Regex {
    crate::re_static!(
        QRC_CONTENT,
        regex::Regex::new(r#"(?i)LyricContent\s*=\s*""#).unwrap()
    )
}

pub fn is_qrc(content: &str) -> bool {
    let lower = content.to_lowercase();
    if lower.contains("<qrcinfos") || lower.contains("lyriccontent=") {
        return true;
    }
    content.lines().any(|line| {
        let trimmed = line.trim();
        let m = match full_match(re_line(), trimmed) {
            Some(m) => m,
            None => return false,
        };
        re_word().captures_iter(&m[3]).next().is_some()
    })
}

pub fn parse_qrc(content: &str) -> Vec<QrcLine> {
    let lyric_content = extract_lyric_content(content);
    let metadata = read_metadata(&lyric_content);
    let mut context = AgentContext::new();
    let mut parsed_lines: Vec<MutableParsedLine> = Vec::new();

    for raw_line in lyric_content.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || full_match(re_meta(), trimmed).is_some() {
            continue;
        }

        let line_match = match full_match(re_line(), trimmed) {
            Some(m) => m,
            None => continue,
        };
        let words: Vec<TimedWord> = re_word()
            .captures_iter(&line_match[3])
            .map(|m| TimedWord {
                text: m[1].to_string(),
                start_time_ms: m[2].parse().unwrap_or(0),
                duration_ms: m[3].parse().unwrap_or(0),
            })
            .filter(|w| !w.text.is_empty())
            .collect();

        if words.is_empty() {
            continue;
        }

        let text: String = words.iter().map(|w| w.text.as_str()).collect();
        let mut parsed_line = MutableParsedLine {
            text,
            start_time_ms: line_match[1].parse().unwrap_or(0),
            duration_ms: line_match[2].parse().unwrap_or(0),
            words,
        };

        if extract_singer(&mut parsed_line, &mut context, parsed_lines.len() < 5, &metadata) {
            parsed_lines.push(parsed_line);
        }
    }

    let total = parsed_lines.len();
    (0..total)
        .map(|index| {
            let line = &parsed_lines[index];
            let next_line_start_ms = parsed_lines.get(index + 1).map(|n| n.start_time_ms);
            let fallback_line_end_ms = line
                .words
                .last()
                .map(|w| w.start_time_ms + w.duration_ms)
                .or(next_line_start_ms)
                .unwrap_or(line.start_time_ms);
            let line_end_ms = if line.duration_ms > 0 {
                line.start_time_ms + line.duration_ms
            } else if let Some(next) = next_line_start_ms {
                next
            } else {
                fallback_line_end_ms
            }
            .max(line.start_time_ms);

            let word_count = line.words.len();
            let words: Vec<(String, f64, f64)> = (0..word_count)
                .map(|word_index| {
                    let word = &line.words[word_index];
                    let next_word_start = line.words.get(word_index + 1).map(|w| w.start_time_ms);
                    let word_end_ms = if word.duration_ms > 0 {
                        word.start_time_ms + word.duration_ms
                    } else if let Some(next) = next_word_start {
                        next
                    } else {
                        line_end_ms
                    }
                    .max(word.start_time_ms);
                    (
                        word.text.clone(),
                        word.start_time_ms as f64 / 1000.0,
                        word_end_ms as f64 / 1000.0,
                    )
                })
                .collect();

            QrcLine {
                text: line.text.trim().to_string(),
                start_time: line.start_time_ms as f64 / 1000.0,
                end_time: line_end_ms as f64 / 1000.0,
                words,
            }
        })
        .collect()
}

fn extract_lyric_content(content: &str) -> String {
    let attribute_match = match re_content_attr().find(content) {
        Some(m) => m,
        None => return content.to_string(),
    };
    let value_start = attribute_match.end();
    let value_end = content[value_start..]
        .find('"')
        .map(|i| value_start + i)
        .unwrap_or(content.len());
    unescape_xml(&content[value_start..value_end])
}

fn unescape_xml(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn read_metadata(content: &str) -> TrackMetadata {
    let mut title = None;
    let mut artist = None;
    for line in content.lines() {
        if let Some(m) = full_match(re_meta(), line.trim()) {
            match m[1].to_lowercase().as_str() {
                "ti" => {
                    let value = m[2].trim();
                    if !value.is_empty() { title = Some(value.to_string()); }
                }
                "ar" => {
                    let value = m[2].trim();
                    if !value.is_empty() { artist = Some(value.to_string()); }
                }
                _ => {}
            }
        }
    }
    TrackMetadata { title, artist }
}

fn extract_singer(
    line: &mut MutableParsedLine,
    context: &mut AgentContext,
    is_first_few_lines: bool,
    metadata: &TrackMetadata,
) -> bool {
    if is_first_few_lines && is_metadata_line(line, metadata) {
        return false;
    }

    let colon_index = line
        .text
        .find(|c| c == ':' || c == '：');
    let colon_index = match colon_index {
        Some(i) => i,
        None => {
            return true; // keep line, agent stays current
        }
    };

    let singer_name = line.text[..colon_index].trim().to_string();
    if is_metadata_prefix(&singer_name) {
        return false;
    }
    if singer_name.is_empty() || singer_name.chars().count() > 30 {
        return true;
    }

    let agent = context
        .aliases
        .entry(singer_name.clone())
        .or_insert_with(|| {
            let normalized = singer_name.to_uppercase();
            if normalized == "合" || normalized == "ALL" || normalized == "合唱" {
                "v1000".to_string()
            } else {
                let id = context.next_voice_id;
                context.next_voice_id += 1;
                format!("v{}", id)
            }
        })
        .clone();
    context.current_singer = Some(agent.clone());

    remove_character_prefix(&mut line.words, colon_index + 1);
    line.text = line.words.iter().map(|w| w.text.as_str()).collect();
    line.text = line.text.trim().to_string();
    if line.text.is_empty() || line.words.is_empty() {
        return false;
    }

    update_line_timing(line);
    true
}

fn is_metadata_line(line: &MutableParsedLine, metadata: &TrackMetadata) -> bool {
    let normalized_text = normalize_for_comparison(&line.text);
    let normalized_title = metadata
        .title
        .as_deref()
        .map(normalize_for_comparison)
        .unwrap_or_default();
    let normalized_artist = metadata
        .artist
        .as_deref()
        .map(normalize_for_comparison)
        .unwrap_or_default();

    if !normalized_title.is_empty() && normalized_text.contains(&normalized_title)
        && (normalized_artist.is_empty() || normalized_text.contains(&normalized_artist))
    {
        return true;
    }
    if !normalized_artist.is_empty() && normalized_text == normalized_artist {
        return true;
    }
    line.words.len() > 2
        && line
            .words
            .iter()
            .all(|w| (w.duration_ms - line.words[0].duration_ms).abs() < 10)
}

fn is_metadata_prefix(value: &str) -> bool {
    let normalized = normalize_for_comparison(value);
    if METADATA_PREFIXES.contains(&normalized.as_str()) {
        return true;
    }
    normalized.ends_with("词")
        || normalized.ends_with("曲")
        || normalized.ends_with("声")
        || normalized.ends_with("音")
}

fn normalize_for_comparison(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn remove_character_prefix(words: &mut Vec<TimedWord>, character_count: usize) {
    let mut remaining = character_count;
    let mut retained: Vec<TimedWord> = Vec::new();
    for word in words.drain(..) {
        if remaining >= word.text.chars().count() {
            remaining -= word.text.chars().count();
        } else if remaining > 0 {
            let retained_text: String = word
                .text
                .chars()
                .skip(remaining)
                .collect::<String>()
                .trim_start()
                .to_string();
            remaining = 0;
            if !retained_text.is_empty() {
                retained.push(TimedWord {
                    text: retained_text,
                    ..word
                });
            }
        } else {
            retained.push(word);
        }
    }
    while retained
        .first()
        .map(|w| w.text.trim().is_empty())
        .unwrap_or(false)
    {
        retained.remove(0);
    }
    if let Some(first) = retained.first_mut() {
        first.text = first.text.trim_start().to_string();
    }
    *words = retained;
}

fn update_line_timing(line: &mut MutableParsedLine) {
    let first = match line.words.first() {
        Some(w) => w.clone(),
        None => return,
    };
    let last = line.words.last().unwrap();
    line.start_time_ms = first.start_time_ms;
    line.duration_ms =
        (last.start_time_ms + last.duration_ms - first.start_time_ms).max(0);
}
