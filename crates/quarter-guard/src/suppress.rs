//! C0 and suppression. A `quarter-guard: ignore C1[,C2...] because <reason>` comment on a
//! finding's line or the line above suppresses those rules. The same without a reason suppresses
//! nothing and is itself a C0 finding at the comment's first character.
use std::collections::{HashMap, HashSet};

use crate::finding::{Finding, Rule, Source};

struct Directive {
    rules: Vec<Rule>,
    reason: bool,
}

/// Parse the text inside a comment (the `#`/`//`/`/* */` markers already removed).
fn parse(inner: &str) -> Option<Directive> {
    let mut s = inner.trim_start();
    s = s.strip_prefix("quarter-guard:")?.trim_start();
    s = s.strip_prefix("ignore")?;
    if !s.starts_with(|c: char| c.is_whitespace()) {
        return None;
    }
    s = s.trim_start();

    let mut rules = Vec::new();
    loop {
        s = s.trim_start();
        let bytes = s.as_bytes();
        if bytes.len() >= 2 && bytes[0] == b'C' && bytes[1].is_ascii_digit() {
            // Read `C` followed by all its digits, so two-digit ids (C10) parse whole.
            let end = 1 + bytes[1..].iter().take_while(|b| b.is_ascii_digit()).count();
            {
                let rule = Rule::parse(&s[..end])?;
                rules.push(rule);
            }
            s = &s[end..];
            let after = s.trim_start();
            if let Some(rest) = after.strip_prefix(',') {
                s = rest;
                continue;
            }
            break;
        }
        return None;
    }
    if rules.is_empty() {
        return None;
    }

    let rest = s.trim_start();
    let reason = rest
        .strip_prefix("because")
        .is_some_and(|r| !r.trim().is_empty());
    Some(Directive { rules, reason })
}

/// Strip the comment marker from a comment node's text, returning the inside.
fn inner(text: &str) -> &str {
    if let Some(r) = text.strip_prefix('#') {
        r
    } else if let Some(r) = text.strip_prefix("//") {
        r
    } else if let Some(r) = text.strip_prefix("/*") {
        r.strip_suffix("*/").unwrap_or(r)
    } else {
        text
    }
}

pub struct Suppressions {
    /// line (1-based) -> rules suppressed on that line.
    per_line: HashMap<usize, HashSet<Rule>>,
}

impl Suppressions {
    pub fn is_suppressed(&self, line: usize, rule: Rule) -> bool {
        self.per_line.get(&line).is_some_and(|s| s.contains(&rule))
    }
}

/// Scan every comment in the tree. Returns the C0 findings and the suppression map.
pub fn scan(root: tree_sitter::Node, src: &Source, path: &str) -> (Vec<Finding>, Suppressions) {
    let mut c0 = Vec::new();
    let mut per_line: HashMap<usize, HashSet<Rule>> = HashMap::new();

    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if node.kind() == "comment" {
            let text = node.utf8_text(src.text.as_bytes()).unwrap_or("");
            if let Some(dir) = parse(inner(text)) {
                let line = node.start_position().row + 1;
                if dir.reason {
                    for rule in dir.rules {
                        per_line.entry(line).or_default().insert(rule);
                        per_line.entry(line + 1).or_default().insert(rule);
                    }
                } else {
                    c0.push(Finding {
                        rule: Rule::C0,
                        path: path.to_string(),
                        line,
                        column: src.char_column(node.start_byte()),
                        match_line: src.line(node.start_position().row).to_string(),
                    });
                }
            }
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            stack.push(child);
        }
    }
    (c0, Suppressions { per_line })
}
