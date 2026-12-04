use serde_json::{Value, json};

use crate::finding::{ALL_RULES, Finding};

pub fn render(findings: &[Finding]) -> String {
    let rules: Vec<Value> = ALL_RULES
        .iter()
        .map(|r| {
            json!({
                "id": r.id(),
                "name": r.name(),
                "shortDescription": { "text": r.name() },
                "help": { "text": r.help() },
                "helpUri": r.source(),
            })
        })
        .collect();

    let results: Vec<Value> = findings
        .iter()
        .map(|f| {
            json!({
                "ruleId": f.rule.id(),
                "level": "warning",
                "message": { "text": format!("{}. Fix: {}", f.rule.name(), f.rule.fix()) },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": f.path },
                        "region": { "startLine": f.line, "startColumn": f.column }
                    }
                }]
            })
        })
        .collect();

    let doc = json!({
        "version": "2.1.0",
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "runs": [{
            "tool": { "driver": {
                "name": "quarter-guard",
                "informationUri": "https://github.com/quarterso/quarter",
                "version": env!("CARGO_PKG_VERSION"),
                "rules": rules,
            }},
            "results": results,
        }]
    });

    let mut out = serde_json::to_string(&doc).expect("serialize sarif");
    out.push('\n');
    out
}
