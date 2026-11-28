// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Stream URL deobfuscation: fetches the YouTube player script, extracts the
//! n-parameter transform and the signature decipher function together with
//! their dependencies, and executes them in an embedded JS engine.

use crate::net::blocking_client;
use boa_engine::{Context, Source};

const MAX_DECLARATIONS: usize = 128;
const MAX_DEPENDENCY_CANDIDATES: usize = 256;
const MAX_PROGRAM_LENGTH: usize = 1_500_000;
const MAX_INPUT_LENGTH: usize = 16_384;
const MAX_OUTPUT_LENGTH: usize = 32_768;

const IDENT_RE: &str = r"^[A-Za-z_$][0-9A-Za-z_$]*$";

const IGNORED_IDENTIFIERS: &[&str] = &[
    "Array", "BigInt", "Boolean", "Date", "Error", "Function", "Intl", "JSON", "Map", "Math",
    "Number", "Object", "Promise", "RegExp", "Set", "String", "Symbol", "Uint8Array", "WeakMap",
    "WeakSet", "clearInterval", "clearTimeout", "decodeURI", "decodeURIComponent", "encodeURI",
    "encodeURIComponent", "isFinite", "isNaN", "parseFloat", "parseInt", "queueMicrotask",
    "setInterval", "setTimeout", "return", "if", "for", "while", "switch", "catch", "function",
    "var", "let", "const", "true", "false", "null", "undefined", "NaN", "console", "window",
    "document", "this", "void", "new", "typeof",
];

pub struct CompiledCipher {
    n_program: Option<Program>,
    signature_program: Option<Program>,
    pub signature_timestamp: Option<i64>,
}

#[derive(Clone)]
struct Program {
    js: String,
    function_name: String,
}

fn runtime() -> &'static std::sync::Mutex<Option<std::sync::Arc<CompiledCipher>>> {
    static RUNTIME: std::sync::OnceLock<std::sync::Mutex<Option<std::sync::Arc<CompiledCipher>>>> =
        std::sync::OnceLock::new();
    RUNTIME.get_or_init(|| std::sync::Mutex::new(None))
}

fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn last_refresh() -> &'static std::sync::Mutex<u64> {
    static LAST: std::sync::OnceLock<std::sync::Mutex<u64>> = std::sync::OnceLock::new();
    LAST.get_or_init(|| std::sync::Mutex::new(0))
}

const REFRESH_INTERVAL_MS: u64 = 60 * 60 * 1000;

/// Ensure the cipher runtime is loaded, refreshing at most once per hour.
pub fn ensure_loaded(force: bool) {
    {
        let last = last_refresh().lock().unwrap_or_else(|e| e.into_inner());
        if !force && now_millis() - *last < REFRESH_INTERVAL_MS {
            return;
        }
    }
    let script = match fetch_player_script() {
        Some(script) => script,
        None => return,
    };
    let compiled = compile(&script);
    if compiled.n_program.is_none()
        && compiled.signature_program.is_none()
        && compiled.signature_timestamp.is_none()
    {
        return;
    }
    if let Ok(mut slot) = runtime().lock() {
        *slot = Some(std::sync::Arc::new(compiled));
    }
    if let Ok(mut last) = last_refresh().lock() {
        *last = now_millis();
    }
}

/// If the URL carries an `n` parameter, transform it so the stream is not
/// throttled. Failure returns the URL untouched.
pub fn deobfuscate_url(url: &str) -> Option<String> {
    ensure_loaded(false);
    let n_value = query_param(url, "n")?;
    if n_value.trim().is_empty() {
        return Some(url.to_string());
    }
    let program = {
        let slot = runtime().lock().ok()?;
        let compiled = slot.as_ref()?;
        compiled.n_program.clone()?
    };
    let transformed = execute_program(&program, &n_value)?;
    Some(set_query_param(url, "n", &transformed))
}

/// Resolve a signatureCipher/cipher payload into a playable URL.
pub fn resolve_cipher_url(cipher_string: &str) -> Option<String> {
    ensure_loaded(false);
    let params = parse_query_string(cipher_string);
    let obfuscated_signature = params.get("s")?.clone();
    let signature_param = params
        .get("sp")
        .filter(|sp| !sp.trim().is_empty())
        .cloned()
        .unwrap_or_else(|| "signature".to_string());
    let url = params.get("url")?.clone();

    let program = {
        let slot = runtime().lock().ok()?;
        let compiled = slot.as_ref()?;
        compiled.signature_program.clone()?
    };
    let deobfuscated = execute_program(&program, &obfuscated_signature)?;
    let with_signature = set_query_param(&url, &signature_param, &deobfuscated);
    deobfuscate_url(&with_signature)
}

fn fetch_player_script() -> Option<String> {
    let client = blocking_client();
    let iframe_body = client
        .get("https://www.youtube.com/iframe_api")
        .header("User-Agent", "Mozilla/5.0 (Linux; Android 15) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/137.0 Mobile Safari/537.36")
        .header("Accept", "text/javascript,text/html;q=0.9,*/*;q=0.1")
        .send()
        .ok()?
        .text()
        .ok()?;

    let re_path = crate::re_static!(
        C_PLAYER_PATH,
        regex::Regex::new(r#""([^"']*(?:/|\\/)s(?:/|\\/)player(?:/|\\/)[A-Za-z0-9_-]+(?:/|\\/)[^"']*base\.js)""#).unwrap()
    );
    let re_player_id = crate::re_static!(
        C_PLAYER_ID,
        regex::Regex::new(r"\\?/s\\?/player\\?/([A-Za-z0-9_-]+)\\?/").unwrap()
    );

    let unescaped_path = re_path
        .captures(&iframe_body)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
        .or_else(|| {
            re_player_id
                .captures(&iframe_body)
                .map(|c| format!("/s/player/{}/player_ias.vflset/en_US/base.js", &c[1]))
        })?;

    let player_url = {
        let unescaped = unescaped_path.replace("\\/", "/");
        if unescaped.starts_with("http") {
            unescaped.to_string()
        } else if unescaped.starts_with("//") {
            format!("https:{}", unescaped)
        } else if unescaped.starts_with('/') {
            format!("https://www.youtube.com{}", unescaped)
        } else {
            format!("https://www.youtube.com/{}", unescaped)
        }
    };

    client
        .get(&player_url)
        .header("User-Agent", "Mozilla/5.0 (Linux; Android 15) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/137.0 Mobile Safari/537.36")
        .header("Accept", "text/javascript,text/html;q=0.9,*/*;q=0.1")
        .send()
        .ok()?
        .text()
        .ok()
}

fn compile(script: &str) -> CompiledCipher {
    let source = script;

    let signature_function = find_function_name(source, &signature_call_patterns());
    let n_function = find_n_transform(source);

    let mut declaration_cache: std::collections::HashMap<String, Option<String>> =
        Default::default();
    let signature_program = signature_function
        .as_ref()
        .and_then(|name| build_program(source, name, &mut declaration_cache));
    let n_program = n_function
        .as_ref()
        .and_then(|name| build_program(source, name, &mut declaration_cache));
    let signature_timestamp = find_signature_timestamp(source);

    CompiledCipher {
        n_program,
        signature_program,
        signature_timestamp,
    }
}

fn signature_call_patterns() -> Vec<regex::Regex> {
    let raw: [&str; 16] = [
        r#"(?:\b|[^A-Za-z0-9$])([A-Za-z0-9$]{2,})\s*=\s*function\(\s*a\s*\)\s*\{\s*a\s*=\s*a\.split\(\s*["']{2}\s*\)"#,
        r#"([A-Za-z0-9_$]+)\s*=\s*function\(\s*([A-Za-z0-9_$]+)\s*\)\s*\{\s*\2\s*=\s*\2\.split\(\s*["']{2}\s*\)\s*;"#,
        r#"function\s+([A-Za-z0-9_$]{2,})\s*\(\s*([A-Za-z0-9_$]+)\s*\)\s*\{\s*\2\s*=\s*\2\.split\(\s*["']{2}\s*\)\s*;"#,
        r"\b[A-Za-z0-9_$]+\s*&&\s*\(\s*[A-Za-z0-9_$]+\s*=\s*([A-Za-z0-9_$]{2,})\(\s*\d+\s*,\s*decodeURIComponent\(\s*[A-Za-z0-9_$]+\s*\)\s*\)",
        r"\b[A-Za-z0-9_$]+\s*&&\s*\(\s*[A-Za-z0-9_$]+\s*=\s*([A-Za-z0-9_$]{2,})\(\s*decodeURIComponent\(\s*[A-Za-z0-9_$]+\s*\)\s*\)",
        r"\bm=([A-Za-z0-9$]{2,})\(\s*decodeURIComponent\(\s*h\.s\s*\)\s*\)",
        r"\bc\s*&&\s*\(\s*c\s*=\s*([A-Za-z0-9$]{2,})\(\s*decodeURIComponent\(\s*c\s*\)\s*\)",
        r#"(?:signature|sig)\s*[,=:]\s*([A-Za-z_$][0-9A-Za-z_$]*)\("#,
        r#"\.set\(\s*["'](?:signature|sig)["']\s*,\s*([A-Za-z_$][0-9A-Za-z_$]*)\("#,
        r#"["']signature["']\s*,\s*([A-Za-z_$][0-9A-Za-z_$]*)\("#,
        r"\bc\s*&&\s*\(\s*c\s*=\s*([A-Za-z_$][0-9A-Za-z_$]*)\(decodeURIComponent",
        r"c\s*&&\s*\(\s*c\s*=\s*decodeURIComponent\s*\([^)]*\)\s*,\s*c\s*=\s*([A-Za-z_$][0-9A-Za-z_$]*)\(",
        r#"\.set\(\s*["']alr["'][^;]*;\s*c\s*&&\s*\(\s*c\s*=\s*([A-Za-z_$][0-9A-Za-z_$]*)\("#,
        r#"(?:\b(?:a|b|c|sig|signature)\s*=\s*|decodeURIComponent\([^)]*\)\s*=\s*)([A-Za-z_$][0-9A-Za-z_$]*)\(decodeURIComponent\("#,
        r"\b([A-Za-z_$][0-9A-Za-z_$]*)\s*=\s*function\s*\(\s*[A-Za-z_$][0-9A-Za-z_$]*\s*\)\s*\{\s*[A-Za-z_$][0-9A-Za-z_$]*\s*=\s*[A-Za-z_$][0-9A-Za-z_$]*\.split\s*\(",
        r#"\.set\(\s*["']sig["']\s*,\s*([A-Za-z_$][0-9A-Za-z_$]*)\("#,
    ];
    raw.iter()
        .map(|p| regex::Regex::new(p).expect("signature pattern"))
        .collect()
}

fn n_call_patterns() -> Vec<regex::Regex> {
    let raw: [&str; 6] = [
        r#"\.get\(\s*["']n["']\s*\)\s*\)\s*&&\s*\(\s*[A-Za-z_$][0-9A-Za-z_$]*\s*=\s*([A-Za-z_$][0-9A-Za-z_$]*)\s*\(\s*[A-Za-z_$][0-9A-Za-z_$]*\s*\)"#,
        r#"\[\s*["']n["']\s*\]\s*\)\s*&&\s*\(\s*[A-Za-z_$][0-9A-Za-z_$]*\s*=\s*([A-Za-z_$][0-9A-Za-z_$]*)\s*\(\s*[A-Za-z_$][0-9A-Za-z_$]*\s*\)"#,
        r"String\.fromCharCode\(\s*110\s*\)[\s\S]{0,256}?&&\s*\(\s*[A-Za-z_$][0-9A-Za-z_$]*\s*=\s*([A-Za-z_$][0-9A-Za-z_$]*)\s*\(\s*[A-Za-z_$][0-9A-Za-z_$]*\s*\)",
        r#"["']nn["']\s*\[\s*\+[A-Za-z_$][0-9A-Za-z_$]*\.[A-Za-z_$][0-9A-Za-z_$]*\s*\][\s\S]{0,512}?&&\s*\(\s*[A-Za-z_$][0-9A-Za-z_$]*\s*=\s*([A-Za-z_$][0-9A-Za-z_$]*)\s*\(\s*[A-Za-z_$][0-9A-Za-z_$]*\s*\)"#,
        r#"\.set\(\s*["']n["']\s*,\s*([A-Za-z_$][0-9A-Za-z_$]*)\s*\("#,
        r"\b([A-Za-z_$][0-9A-Za-z_$]*)\s*=\s*([A-Za-z_$][0-9A-Za-z_$]*)\s*\[\s*\d+\s*\]\s*\(\s*([A-Za-z_$][0-9A-Za-z_$]*)\s*\)",
    ];
    raw.iter()
        .map(|p| regex::Regex::new(p).expect("n call pattern"))
        .collect()
}

#[allow(dead_code)]
fn n_transform_markers() -> Vec<regex::Regex> {
    let raw: [&str; 5] = [
        r#"["']nn["']\s*\[\s*\+"#,
        r"String\.fromCharCode\(\s*110\s*\)",
        r#"\.get\(\s*["']n["']\s*\)\s*\)\s*&&"#,
        r#"\[\s*["']n["']\s*\]\s*\)\s*&&"#,
        r#"\.set\(\s*["']n["']\s*,"#,
    ];
    raw.iter()
        .map(|p| regex::Regex::new(p).expect("n marker"))
        .collect()
}

fn signature_timestamp_patterns() -> Vec<regex::Regex> {
    let raw: [&str; 3] = [
        r#"signatureTimestamp["']?\s*[:=]\s*(\d{4,8})"#,
        r#"["']STS["']\s*:\s*(\d{4,8})"#,
        r"\bsts\s*[:=]\s*(\d{4,8})",
    ];
    raw.iter()
        .map(|p| regex::Regex::new(p).expect("sts pattern"))
        .collect()
}

fn find_function_name(source: &str, patterns: &[regex::Regex]) -> Option<String> {
    let re_identifier = crate::re_static!(
        C_IDENTIFIER,
        regex::Regex::new(IDENT_RE).unwrap()
    );
    for pattern in patterns {
        if let Some(captures) = pattern.captures(source) {
            if let Some(name) = captures.get(1) {
                let name = name.as_str();
                if re_identifier.is_match(name) {
                    return Some(name.to_string());
                }
            }
        }
    }
    None
}

fn find_n_transform(source: &str) -> Option<String> {
    if let Some(name) = find_function_name(source, &n_call_patterns()) {
        return Some(name);
    }
    // Indexed call form: function name comes from an array literal.
    let re_indexed = crate::re_static!(
        C_N_INDEXED,
        regex::Regex::new(
            r#"\.get\(\s*["']n["']\s*\)\s*\)\s*&&\s*\(\s*[A-Za-z_$][0-9A-Za-z_$]*\s*=\s*([A-Za-z_$][0-9A-Za-z_$]*)\s*\[\s*(\d+)\s*\]\s*\("#
        ).unwrap()
    );
    if let Some(m) = re_indexed.captures(source) {
        let array_name: &str = &m[1];
        let index: usize = m.get(2).map(|g| g.as_str().parse().unwrap_or(0)).unwrap_or(0);
        if let Some(resolved) = resolve_array_element(source, array_name, index) {
            return Some(resolved);
        }
    }
    None
}

fn resolve_array_element(source: &str, array_name: &str, index: usize) -> Option<String> {
    let escaped = regex::escape(array_name);
    let pattern = regex::Regex::new(&format!(
        r"(?:^|[;,])\s*(?:var|let|const)?\s*{}\s*=\s*\[([^\]]*)\]",
        escaped
    ))
    .ok()?;
    let captures = pattern.captures(source)?;
    let elements: Vec<&str> = captures[1].split(',').collect();
    let element = elements.get(index)?.trim().to_string();
    let re_identifier = crate::re_static!(
        C_IDENTIFIER,
        regex::Regex::new(IDENT_RE).unwrap()
    );
    if re_identifier.is_match(&element) {
        Some(element)
    } else {
        None
    }
}

fn find_signature_timestamp(source: &str) -> Option<i64> {
    for pattern in signature_timestamp_patterns() {
        if let Some(captures) = pattern.captures(source) {
            if let Some(value) = captures.get(1) {
                if let Ok(parsed) = value.as_str().parse::<i64>() {
                    return Some(parsed);
                }
            }
        }
    }
    None
}

/// Collect the root declaration plus every declaration it references, in
/// dependency order, wrapped so the script can run standalone.
fn build_program(
    source: &str,
    root_name: &str,
    declaration_cache: &mut std::collections::HashMap<String, Option<String>>,
) -> Option<Program> {
    let mut declarations: Vec<(String, String)> = Vec::new();
    let mut declared: std::collections::HashSet<String> = Default::default();
    let mut namespace_owners: Vec<String> = Vec::new();
    let mut pending: std::collections::VecDeque<String> = Default::default();
    let mut discovered: std::collections::HashSet<String> = Default::default();

    let re_identifier = crate::re_static!(
        C_IDENTIFIER,
        regex::Regex::new(IDENT_RE).unwrap()
    );
    let re_dependency = crate::re_static!(
        C_DEP,
        regex::Regex::new(r"\b([A-Za-z_$][0-9A-Za-z_$]*)\s*\(").unwrap()
    );
    let re_qualified = crate::re_static!(
        C_QUALIFIED,
        regex::Regex::new(r"\b([A-Za-z_$][0-9A-Za-z_$]*\.[A-Za-z_$][0-9A-Za-z_$]*)\b").unwrap()
    );
    let re_property_owner = crate::re_static!(
        C_PROP,
        regex::Regex::new(r"\b([A-Za-z_$][0-9A-Za-z_$]*)\s*(?:\.|\[)").unwrap()
    );

    let enqueue = |name: &str,
                       discovered: &mut std::collections::HashSet<String>,
                       pending: &mut std::collections::VecDeque<String>| {
        if discovered.len() >= MAX_DEPENDENCY_CANDIDATES
            || IGNORED_IDENTIFIERS.contains(&name)
            || !discovered.insert(name.to_string())
        {
            return;
        }
        pending.push_back(name.to_string());
    };

    enqueue(root_name, &mut discovered, &mut pending);

    while let Some(name) = pending.pop_front() {
        if declarations.len() >= MAX_DECLARATIONS {
            break;
        }
        if namespace_owners.contains(&name) {
            continue;
        }
        let declaration = if let Some(cached) = declaration_cache.get(&name) {
            cached.clone()
        } else {
            let found = find_declaration(source, &name);
            declaration_cache.insert(name.clone(), found.clone());
            found
        };
        let declaration = match declaration {
            Some(d) => d,
            None => continue,
        };
        if !declared.contains(&name) {
            declared.insert(name.clone());
            declarations.push((name.clone(), declaration.clone()));
        }

        let owner = name.split('.').next().unwrap_or("").to_string();
        if !owner.is_empty() && !namespace_owners.contains(&owner) {
            namespace_owners.push(owner);
        }

        let mut referenced: Vec<String> = Vec::new();
        for captures in re_dependency.captures_iter(&declaration) {
            let candidate: &str = &captures[1];
            if re_identifier.is_match(candidate) {
                referenced.push(candidate.to_string());
            }
        }
        for captures in re_qualified.captures_iter(&declaration) {
            let qualified: &str = &captures[1];
            let owner = qualified.split('.').next().unwrap_or("");
            if !IGNORED_IDENTIFIERS.contains(&owner) {
                referenced.push(qualified.to_string());
            }
        }
        for captures in re_property_owner.captures_iter(&declaration) {
            let candidate: &str = &captures[1];
            if re_identifier.is_match(candidate) {
                referenced.push(candidate.to_string());
            }
        }
        for candidate in referenced {
            enqueue(&candidate, &mut discovered, &mut pending);
        }
    }

    if !declared.contains(root_name) {
        return None;
    }

    let mut program = String::from("var window=this;var globalThis=this;var self=this;\n");
    for owner in &namespace_owners {
        program.push_str(&format!("var {}={{}};\n", owner));
    }
    for (_, declaration) in declarations.iter().rev() {
        program.push_str(declaration);
        program.push('\n');
    }

    if program.len() > MAX_PROGRAM_LENGTH {
        return None;
    }
    Some(Program {
        js: program,
        function_name: root_name.to_string(),
    })
}

fn is_js_identifier_part(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$'
}

fn find_declaration(source: &str, name: &str) -> Option<String> {
    let bytes = source.as_bytes();
    let name_bytes = name.as_bytes();
    let mut search_start = 0usize;

    while search_start < bytes.len() {
        let name_start = match find_subsequence(&bytes[search_start..], name_bytes) {
            Some(offset) => search_start + offset,
            None => return None,
        };
        search_start = name_start + name_bytes.len();

        let before_ok = name_start == 0
            || !is_js_identifier_part(bytes[name_start - 1]);
        let after_index = name_start + name_bytes.len();
        let after_ok = after_index >= bytes.len()
            || !is_js_identifier_part(bytes[after_index]);
        if !before_ok || !after_ok {
            continue;
        }

        // `function name(` followed by a balanced body.
        if let Some(declaration_start) = find_function_declaration_start(bytes, name_start) {
            let after_name = skip_whitespace_forward(bytes, name_start + name_bytes.len());
            if bytes.get(after_name) == Some(&b'(') {
                if let Some(declaration_end) =
                    find_balanced_declaration_end(bytes, after_name, b'{', b'}')
                {
                    return normalize_declaration(
                        std::str::from_utf8(&bytes[declaration_start..=declaration_end.min(bytes.len() - 1)]).ok()?,
                    );
                }
            }
        }

        // `name = <initializer>`
        let equals_index = skip_whitespace_forward(bytes, name_start + name_bytes.len());
        if bytes.get(equals_index) != Some(&b'=') {
            continue;
        }
        if bytes.get(equals_index + 1) == Some(&b'=')
            || bytes.get(equals_index + 1) == Some(&b'>')
        {
            continue;
        }
        let declaration_start = find_assignment_declaration_start(bytes, name_start, name);
        let initializer_start = skip_whitespace_forward(bytes, equals_index + 1);
        let declaration_end = find_initializer_end(bytes, initializer_start)?;
        return normalize_declaration(
            std::str::from_utf8(&bytes[declaration_start..=declaration_end.min(bytes.len() - 1)])
                .ok()?,
        );
    }
    None
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

fn find_function_declaration_start(bytes: &[u8], name_start: usize) -> Option<usize> {
    if name_start == 0 || !bytes[name_start - 1].is_ascii_whitespace() {
        return None;
    }
    let keyword_end = skip_whitespace_backward(bytes, name_start - 1);
    // keyword_start = keyword_end - ("function".len() - 1)
    let keyword_start = keyword_end.checked_sub("function".len() - 1)?;
    if &bytes[keyword_start..=keyword_end] != b"function" {
        return None;
    }
    if keyword_start > 0 && is_js_identifier_part(bytes[keyword_start - 1]) {
        return None;
    }
    Some(keyword_start)
}

fn find_assignment_declaration_start(bytes: &[u8], name_start: usize, name: &str) -> usize {
    let mut declaration_start = name_start;
    if !name.contains('.') && name_start > 0 && bytes[name_start - 1].is_ascii_whitespace() {
        let keyword_end = skip_whitespace_backward(bytes, name_start - 1);
        for keyword in ["var", "let", "const"] {
            // keyword_start = keyword_end - (keyword.len() - 1)
            if let Some(keyword_start) = keyword_end.checked_sub(keyword.len() - 1) {
                if &bytes[keyword_start..=keyword_end] == keyword.as_bytes()
                    && (keyword_start == 0 || !is_js_identifier_part(bytes[keyword_start - 1]))
                {
                    declaration_start = keyword_start;
                    break;
                }
            }
        }
    }
    declaration_start
}

fn skip_whitespace_forward(bytes: &[u8], mut start: usize) -> usize {
    while start < bytes.len() && bytes[start].is_ascii_whitespace() {
        start += 1;
    }
    start
}

fn skip_whitespace_backward(bytes: &[u8], mut start: usize) -> usize {
    while start > 0 && bytes[start].is_ascii_whitespace() {
        start -= 1;
    }
    start
}

fn normalize_declaration(raw: &str) -> Option<String> {
    let mut declaration = raw.trim_start_matches([',', ';']).trim().to_string();
    if declaration.contains('=')
        && !declaration.starts_with("var ")
        && !declaration.starts_with("let ")
        && !declaration.starts_with("const ")
        && !declaration.contains('.')
    {
        let lhs = declaration.split('=').next()?.trim();
        let re_identifier = crate::re_static!(
            C_IDENTIFIER,
            regex::Regex::new(IDENT_RE).unwrap()
        );
        if re_identifier.is_match(lhs) {
            declaration = format!("var {}", declaration);
        }
    }
    if !declaration.ends_with(';') {
        declaration.push(';');
    }
    Some(declaration)
}

fn find_initializer_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut parentheses = 0i32;
    let mut brackets = 0i32;
    let mut braces = 0i32;
    let mut quote: Option<u8> = None;
    let mut escaped = false;
    let mut index = start;
    while index < bytes.len() {
        let current = bytes[index];
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if current == b'\\' {
                escaped = true;
            } else if current == q {
                quote = None;
            }
            index += 1;
            continue;
        }
        match current {
            b'\'' | b'"' | b'`' => quote = Some(current),
            b'(' => parentheses += 1,
            b')' => parentheses -= 1,
            b'[' => brackets += 1,
            b']' => brackets -= 1,
            b'{' => braces += 1,
            b'}' => braces -= 1,
            b',' | b';' => {
                if parentheses == 0 && brackets == 0 && braces == 0 {
                    return Some(index.saturating_sub(1));
                }
            }
            _ => {}
        }
        index += 1;
    }
    None
}

fn find_balanced_declaration_end(bytes: &[u8], search_start: usize, open: u8, close: u8) -> Option<usize> {
    let opening = find_subsequence(&bytes[search_start..], &[open])? + search_start;
    let mut depth = 0i32;
    let mut quote: Option<u8> = None;
    let mut escaped = false;
    let mut line_comment = false;
    let mut block_comment = false;
    let mut index = opening;

    while index < bytes.len() {
        let current = bytes[index];
        let next = bytes.get(index + 1).copied();
        if line_comment {
            if current == b'\n' {
                line_comment = false;
            }
        } else if block_comment {
            if current == b'*' && next == Some(b'/') {
                block_comment = false;
                index += 1;
            }
        } else if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if current == b'\\' {
                escaped = true;
            } else if current == q {
                quote = None;
            }
        } else if current == b'/' && next == Some(b'/') {
            line_comment = true;
            index += 1;
        } else if current == b'/' && next == Some(b'*') {
            block_comment = true;
            index += 1;
        } else if current == b'\'' || current == b'"' || current == b'`' {
            quote = Some(current);
        } else if current == open {
            depth += 1;
        } else if current == close {
            depth -= 1;
            if depth == 0 {
                // Include an immediately following semicolon.
                for offset in 0..=2 {
                    if bytes.get(index + offset) == Some(&b';') {
                        return Some(index + offset);
                    }
                }
                return Some(index);
            }
        }
        index += 1;
    }
    None
}

fn execute_program(program: &Program, input: &str) -> Option<String> {
    if input.is_empty() || input.len() > MAX_INPUT_LENGTH {
        return None;
    }
    let mut context = Context::default();
    context
        .eval(Source::from_bytes(program.js.as_bytes()))
        .ok()?;
    let call = format!(
        "{}({})",
        program.function_name,
        serde_json::to_string(input).ok()?
    );
    let result = context
        .eval(Source::from_bytes(call.as_bytes()))
        .ok()?;
    let output = result.to_string(&mut context).ok()?.to_std_string_escaped();
    if output.is_empty() || output.len() > MAX_OUTPUT_LENGTH {
        return None;
    }
    let re_safe = crate::re_static!(
        C_SAFE_OUT,
        regex::Regex::new(r"^[A-Za-z0-9._~!$&'()*+,;=:@/?%-]+$").unwrap()
    );
    if !re_safe.is_match(&output) {
        return None;
    }
    Some(output)
}

fn parse_query_string(query: &str) -> std::collections::HashMap<String, String> {
    let mut out = std::collections::HashMap::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let mut parts = pair.splitn(2, '=');
        let key = parts.next().unwrap_or("");
        let value = parts.next().unwrap_or("");
        if key.is_empty() {
            continue;
        }
        out.insert(percent_decode(key), percent_decode(value));
    }
    out
}

fn query_param(url: &str, key: &str) -> Option<String> {
    let query = url.split_once('?').map(|(_, q)| q).unwrap_or("");
    parse_query_string(query).get(key).cloned()
}

fn set_query_param(url: &str, key: &str, value: &str) -> String {
    let (base, query) = url.split_once('?').map(|(b, q)| (b.to_string(), q.to_string())).unwrap_or((url.to_string(), String::new()));
    let mut kept: Vec<String> = query
        .split('&')
        .filter(|pair| {
            let pair_key = pair.split('=').next().unwrap_or("");
            !pair.is_empty() && percent_decode(pair_key) != key
        })
        .map(str::to_string)
        .collect();
    kept.push(format!("{}={}", percent_encode(key), percent_encode(value)));
    format!("{}?{}", base, kept.join("&"))
}

fn percent_decode(value: &str) -> String {
    let mut out = Vec::new();
    let bytes = value.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(byte) = u8::from_str_radix(&value[i + 1..i + 3], 16) {
                out.push(byte);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn percent_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.as_bytes() {
        let c = *byte as char;
        if c.is_ascii_alphanumeric() || "-_.~".contains(c) {
            out.push(c);
        } else {
            out.push_str(&format!("%{:02X}", byte));
        }
    }
    out
}
