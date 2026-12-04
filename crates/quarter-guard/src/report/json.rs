use serde::Serialize;

use crate::finding::Finding;

#[derive(Serialize)]
struct Row<'a> {
    rule: &'a str,
    path: &'a str,
    line: usize,
    column: usize,
    #[serde(rename = "match")]
    matched: String,
    fix: &'a str,
    source: &'a str,
}

pub fn render(findings: &[Finding]) -> String {
    let rows: Vec<Row> = findings
        .iter()
        .map(|f| Row {
            rule: f.rule.id(),
            path: &f.path,
            line: f.line,
            column: f.column,
            matched: super::hide_keys(&f.match_line),
            fix: f.rule.fix(),
            source: f.rule.source(),
        })
        .collect();
    let mut out = serde_json::to_string(&rows).expect("serialize findings");
    out.push('\n');
    out
}
