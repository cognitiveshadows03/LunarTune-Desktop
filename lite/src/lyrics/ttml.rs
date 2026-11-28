// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Port of the shared TTML parser: word-timed lines out of `<p>`/`<span>`
//! elements with begin/end/dur timings.

use crate::xml::{parse, Element, Node};

pub struct TtmlLine {
    pub text: String,
    pub start_time: f64,
    pub end_time: f64,
    pub words: Vec<(String, f64, f64)>,
}

struct TimingContext {
    tick_rate: f64,
    frame_rate: f64,
}

pub fn parse_ttml(ttml: &str) -> Vec<TtmlLine> {
    let doc = match parse(ttml) {
        Some(doc) => doc,
        None => return Vec::new(),
    };
    let timing = read_timing_context(&doc);
    let mut lines: Vec<TtmlLine> = Vec::new();

    // First pass: <p> elements nested inside a <div>.
    let all = doc.all_elements();
    for div in all.iter().filter(|e| e.tag_is("div")) {
        for p in div.all_elements().into_iter().filter(|e| e.tag_is("p")) {
            if let Some(line) = parse_p(p, &timing) {
                lines.push(line);
            }
        }
    }

    // Fallback: any <p> elements anywhere in the document.
    if lines.is_empty() {
        for p in all.iter().filter(|e| e.tag_is("p")) {
            if let Some(line) = parse_p(p, &timing) {
                lines.push(line);
            }
        }
    }

    lines.sort_by(|a, b| a.start_time.partial_cmp(&b.start_time).unwrap_or(std::cmp::Ordering::Equal));
    lines
}

fn parse_p(p: &Element, timing: &TimingContext) -> Option<TtmlLine> {
    let begin = p.attr_by_suffix("begin")?;
    let start_time = parse_time(begin, timing);
    let end_time = match p.attr_by_suffix("end").filter(|s| !s.is_empty()) {
        Some(end) => parse_time(end, timing),
        None => match p.attr_by_suffix("dur").filter(|s| !s.is_empty()) {
            Some(dur) => start_time + parse_time(dur, timing),
            None => start_time + 5.0,
        },
    };

    let mut words: Vec<(String, f64, f64)> = Vec::new();
    let mut line_text = String::new();
    parse_span_elements(
        p,
        &mut words,
        &mut line_text,
        start_time,
        end_time,
        false,
        timing,
    );

    if line_text.trim().is_empty() {
        let direct = p.direct_text();
        let trimmed = direct.trim();
        if !trimmed.is_empty() {
            line_text.push_str(trimmed);
        }
    }

    let text = line_text.trim().to_string();
    if text.is_empty() {
        return None;
    }
    Some(TtmlLine {
        text,
        start_time,
        end_time,
        words,
    })
}

fn parse_span_elements(
    element: &Element,
    words: &mut Vec<(String, f64, f64)>,
    line_text: &mut String,
    line_start: f64,
    line_end: f64,
    is_background: bool,
    timing: &TimingContext,
) {
    let _ = is_background;
    for child in &element.children {
        match child {
            Node::Element(child_element) => {
                if !child_element.tag_is("span") {
                    continue;
                }
                let role = child_element
                    .attr("role")
                    .or_else(|| child_element.attr_by_suffix("role"))
                    .unwrap_or("");
                let is_bg_span = role == "x-bg" || is_background;

                let word_begin = child_element.attr_by_suffix("begin").unwrap_or("");
                let word_end = child_element.attr_by_suffix("end").unwrap_or("");
                let word_dur = child_element.attr_by_suffix("dur").unwrap_or("");
                let has_explicit_timing =
                    !word_begin.is_empty() && (!word_end.is_empty() || !word_dur.is_empty());

                let nested_spans = child_element
                    .all_elements()
                    .into_iter()
                    .any(|e| e.tag_is("span"));
                let has_direct_span_children = child_element
                    .children
                    .iter()
                    .any(|c| matches!(c, Node::Element(e) if e.tag_is("span")));

                if nested_spans && has_direct_span_children && !has_explicit_timing {
                    parse_span_elements(
                        child_element,
                        words,
                        line_text,
                        line_start,
                        line_end,
                        is_bg_span,
                        timing,
                    );
                } else {
                    let word_text = if nested_spans {
                        // Whole text content, including nested elements.
                        collect_text(child_element)
                    } else {
                        child_element.direct_text()
                    };
                    if !word_text.is_empty() {
                        line_text.push_str(&word_text);
                        if has_explicit_timing {
                            let raw_start = parse_time(word_begin, timing);
                            let raw_end = if !word_end.is_empty() {
                                parse_time(word_end, timing)
                            } else {
                                raw_start + parse_time(word_dur, timing)
                            };
                            let word_start = normalize_child_time(
                                raw_start,
                                line_start,
                                line_end,
                                line_start,
                            );
                            let word_end = normalize_child_time(
                                raw_end,
                                line_start,
                                line_end,
                                line_end,
                            )
                            .max(word_start);
                            let trimmed = word_text.trim().to_string();
                            if !trimmed.is_empty() {
                                words.push((trimmed, word_start, word_end));
                            }
                        }
                    }
                }
            }
            Node::Text(text) => {
                if !text.trim().is_empty() {
                    line_text.push_str(text);
                } else if !text.is_empty() && !text.contains('\n') {
                    if let Some(last) = words.last_mut() {
                        if !last.0.ends_with(' ') {
                            line_text.push(' ');
                            last.0.push(' ');
                        }
                    }
                }
            }
        }
    }
}

fn collect_text(element: &Element) -> String {
    let mut out = String::new();
    for child in &element.children {
        match child {
            Node::Text(t) => out.push_str(t),
            Node::Element(e) => out.push_str(&collect_text(e)),
        }
    }
    out
}

fn normalize_child_time(raw: f64, line_start: f64, line_end: f64, fallback: f64) -> f64 {
    if !raw.is_finite() {
        return fallback;
    }
    let line_duration = (line_end - line_start).max(0.0);
    let is_probably_relative = raw < (line_start - 0.25) && raw <= (line_duration + 1.0);
    let adjusted = if is_probably_relative {
        line_start + raw
    } else {
        raw
    };
    adjusted.clamp(line_start.max(0.0), line_end.max(line_start))
}

fn read_timing_context(root: &Element) -> TimingContext {
    let base_frame_rate: f64 = root
        .attr_by_suffix("frameRate")
        .and_then(|v| v.parse().ok())
        .unwrap_or(30.0);
    let frame_rate_multiplier = root
        .attr_by_suffix("frameRateMultiplier")
        .and_then(|raw| {
            let parts: Vec<f64> = raw.split_whitespace().filter_map(|p| p.parse().ok()).collect();
            if parts.len() == 2 && parts[1] != 0.0 {
                Some(parts[0] / parts[1])
            } else {
                None
            }
        })
        .unwrap_or(1.0);
    let frame_rate = (base_frame_rate * frame_rate_multiplier).max(1.0);
    let tick_rate = root
        .attr_by_suffix("tickRate")
        .and_then(|v| v.parse().ok())
        .unwrap_or(frame_rate.max(1.0));
    TimingContext {
        tick_rate,
        frame_rate,
    }
}

fn parse_time(time_str: &str, timing: &TimingContext) -> f64 {
    let raw = time_str.trim();
    if raw.is_empty() {
        return 0.0;
    }

    // Offset form: 12h / 34m / 56s / 78ms / 12f / 34t
    let re_offset = crate::re_static!(
        R_OFFSET,
        regex::Regex::new(r"^([0-9]+(?:\.[0-9]+)?)(h|ms|m|s|f|t)$").unwrap()
    );
    if let Some(m) = re_offset.captures(raw) {
        let value: f64 = m[1].parse().unwrap_or(0.0);
        return match m[2].to_lowercase().as_str() {
            "h" => value * 3600.0,
            "m" => value * 60.0,
            "s" => value,
            "ms" => value / 1000.0,
            "f" => value / timing.frame_rate,
            "t" => value / timing.tick_rate,
            _ => value,
        };
    }

    // Clock form: hh:mm:ss(.fff) or mm:ss(.fff) or hh:mm:ss:frames,
    // possibly with ';' separators and trailing unit letters.
    let clean_clock: String = {
        let s = raw.replace(';', ":");
        let trimmed: String = s
            .trim_end_matches(|c: char| c.is_ascii_alphabetic())
            .to_string();
        trimmed
    };

    if clean_clock.contains(':') {
        let parts: Vec<f64> = clean_clock
            .split(':')
            .map(|p| p.parse::<f64>().unwrap_or(0.0))
            .collect();
        return match parts.len() {
            2 => parts[0] * 60.0 + parts[1],
            3 => parts[0] * 3600.0 + parts[1] * 60.0 + parts[2],
            4 => parts[0] * 3600.0 + parts[1] * 60.0 + parts[2] + (parts[3] / timing.frame_rate),
            _ => clean_clock.parse().unwrap_or(0.0),
        };
    }

    raw.parse().unwrap_or(0.0)
}
