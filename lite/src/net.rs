// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Shared HTTP plumbing for every lyrics provider and the InnerTube client.

use std::time::Duration;

pub fn blocking_client() -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .gzip(true)
        .timeout(Duration::from_secs(20))
        .connect_timeout(Duration::from_secs(15))
        .user_agent("LunarTuneLite/0.1")
        .build()
        .unwrap_or_else(|_| reqwest::blocking::Client::new())
}

/// GET that returns the body text on 2xx only.
pub fn get_text(client: &reqwest::blocking::Client, url: &str) -> Option<String> {
    let response = client.get(url).send().ok()?;
    if !response.status().is_success() {
        return None;
    }
    response.text().ok()
}

/// GET a JSON document on 2xx only.
pub fn get_json(client: &reqwest::blocking::Client, url: &str) -> Option<serde_json::Value> {
    let response = client.get(url).send().ok()?;
    if !response.status().is_success() {
        return None;
    }
    response.json::<serde_json::Value>().ok()
}

pub fn dig<'a>(value: &'a serde_json::Value, path: &[&str]) -> Option<&'a serde_json::Value> {
    let mut current = value;
    for key in path {
        current = current.get(key)?;
    }
    Some(current)
}

#[allow(dead_code)]
pub fn as_str(value: &serde_json::Value) -> Option<&str> {
    value.as_str()
}

#[allow(dead_code)]
pub fn as_i64(value: &serde_json::Value) -> Option<i64> {
    value.as_i64()
}
