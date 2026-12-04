//! The three output formats. All read the same sorted findings; JSON and SARIF carry the matched
//! source line, with any key-shaped string literal hidden.
mod json;
mod sarif;
mod text;

use crate::finding::Finding;

#[derive(Clone, Copy)]
pub enum Format {
    Text,
    Json,
    Sarif,
}

pub fn render(format: Format, findings: &[Finding]) -> String {
    match format {
        Format::Text => text::render(findings),
        Format::Json => json::render(findings),
        Format::Sarif => sarif::render(findings),
    }
}

/// Replace a key-shaped string literal with `"<hidden>"` so no secret is ever printed.
/// Key-shaped means it starts with sk_, rk_, `pk_live`_ or whsec_, or is a run of 24 or more of
/// `[A-Za-z0-9_]`.
pub(crate) fn hide_keys(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if (c == b'"' || c == b'\'' || c == b'`')
            && let Some(close) = bytes[i + 1..].iter().position(|&b| b == c)
        {
            let end = i + 1 + close;
            let inner = &line[i + 1..end];
            if is_key_shaped(inner) {
                out.push_str("\"<hidden>\"");
            } else {
                out.push_str(&line[i..=end]);
            }
            i = end + 1;
            continue;
        }
        out.push(c as char);
        i += 1;
    }
    out
}

fn is_key_shaped(s: &str) -> bool {
    if s.starts_with("sk_")
        || s.starts_with("rk_")
        || s.starts_with("pk_live_")
        || s.starts_with("whsec_")
    {
        return true;
    }
    s.len() >= 24 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
