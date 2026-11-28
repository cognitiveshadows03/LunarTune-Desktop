// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Minimal DOM tree over quick-xml, enough for TTML parsing.

use quick_xml::events::Event;
use quick_xml::Reader;

#[derive(Debug, Clone)]
pub enum Node {
    Element(Element),
    Text(String),
}

#[derive(Debug, Clone)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

impl Element {
    /// Attribute lookup that mirrors the Kotlin `readAttributeBySuffix`:
    /// exact name (case-insensitive) or any namespaced `xxx:suffix` match.
    pub fn attr_by_suffix(&self, suffix: &str) -> Option<&str> {
        if let Some(v) = self.attr(suffix) {
            if !v.trim().is_empty() {
                return Some(v);
            }
        }
        for (name, value) in &self.attrs {
            let lower = name.to_lowercase();
            if lower == suffix.to_lowercase() || lower.ends_with(&format!(":{}", suffix.to_lowercase())) {
                let v = value.trim();
                if !v.is_empty() {
                    return Some(v);
                }
            }
        }
        None
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        for (n, v) in &self.attrs {
            if n == name {
                return Some(v);
            }
        }
        None
    }

    /// Direct text children only.
    pub fn direct_text(&self) -> String {
        let mut out = String::new();
        for child in &self.children {
            if let Node::Text(t) = child {
                out.push_str(t);
            }
        }
        out
    }

    /// All descendant elements, depth-first (the Kotlin `getElementsByTagName("*")`).
    pub fn all_elements(&self) -> Vec<&Element> {
        let mut out = Vec::new();
        collect_elements(self, &mut out);
        out
    }

    pub fn tag_is(&self, name: &str) -> bool {
        self.name.to_lowercase().ends_with(name)
    }
}

fn collect_elements<'a>(el: &'a Element, out: &mut Vec<&'a Element>) {
    for child in &el.children {
        if let Node::Element(c) = child {
            out.push(c);
            collect_elements(c, out);
        }
    }
}

/// Parse XML into a DOM tree. Malformed documents return None.
pub fn parse(xml: &str) -> Option<Element> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut stack: Vec<Element> = Vec::new();
    let mut buffer = Vec::new();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let mut attrs = Vec::new();
                for a in e.attributes().flatten() {
                    let key = String::from_utf8_lossy(a.key.as_ref()).to_string();
                    let value = String::from_utf8_lossy(&a.value).to_string();
                    attrs.push((key, value));
                }
                stack.push(Element {
                    name,
                    attrs,
                    children: Vec::new(),
                });
            }
            Ok(Event::Empty(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let mut attrs = Vec::new();
                for a in e.attributes().flatten() {
                    let key = String::from_utf8_lossy(a.key.as_ref()).to_string();
                    let value = String::from_utf8_lossy(&a.value).to_string();
                    attrs.push((key, value));
                }
                let empty = Element {
                    name,
                    attrs,
                    children: Vec::new(),
                };
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(Node::Element(empty));
                } else {
                    return Some(empty);
                }
            }
            Ok(Event::Text(t)) => {
                if let Some(parent) = stack.last_mut() {
                    parent
                        .children
                        .push(Node::Text(String::from_utf8_lossy(&t).to_string()));
                }
            }
            Ok(Event::CData(t)) => {
                if let Some(parent) = stack.last_mut() {
                    parent
                        .children
                        .push(Node::Text(String::from_utf8_lossy(&t).to_string()));
                }
            }
            Ok(Event::End(_)) => {
                let finished = stack.pop();
                match (finished, stack.last_mut()) {
                    (Some(f), Some(parent)) => parent.children.push(Node::Element(f)),
                    (Some(root), None) => return Some(root),
                    (None, _) => {}
                }
            }
            Ok(Event::Eof) => {
                // Unclosed elements: bubble the last one up as the root.
                while let Some(finished) = stack.pop() {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(Node::Element(finished));
                    } else {
                        return Some(finished);
                    }
                }
                return None;
            }
            Ok(_) => {}
            Err(_) => return None,
        }
        buffer.clear();
    }
}
