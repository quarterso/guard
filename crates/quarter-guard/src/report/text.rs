use std::fmt::Write;

use crate::finding::{ALL_RULES, Finding};

pub fn render(findings: &[Finding]) -> String {
    let mut out = String::new();
    for f in findings {
        let _ = writeln!(
            out,
            "{}:{}:{} {} {}. Fix: {} Source: {}",
            f.path,
            f.line,
            f.column,
            f.rule.id(),
            f.rule.name(),
            f.rule.fix(),
            f.rule.source(),
        );
    }
    for rule in ALL_RULES {
        let count = findings.iter().filter(|f| f.rule == rule).count();
        if count > 0 {
            let _ = writeln!(out, "{}: {count}", rule.id());
        }
    }
    out
}
