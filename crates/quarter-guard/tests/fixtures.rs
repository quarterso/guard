// SPDX-License-Identifier: Apache-2.0
// Quarter Guard against the findings worked out by hand, written from the F4 spec before the code. Run in
// fixtures/guard, `quarter-guard check . --format json` reports exactly fixtures/guard/expected.json (rule, path, line,
// column), no good_* file has a finding, the exit status is 1, and a rerun prints the same bytes.
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

fn guard_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/guard")
}

fn run(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_quarter-guard"))
        .args(args)
        .current_dir(guard_dir())
        .output()
        .unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

fn keys(findings: &Value) -> Vec<(String, String, u64, u64)> {
    findings
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["rule"].as_str().unwrap().to_owned(),
                f["path"].as_str().unwrap().to_owned(),
                f["line"].as_u64().unwrap(),
                f["column"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn every_expected_finding_and_nothing_else() {
    let (code, out, err) = run(&["check", ".", "--format", "json"]);
    assert_eq!(code, 1, "{err}");
    let got: Value = serde_json::from_str(&out).unwrap();
    let want: Value =
        serde_json::from_str(&std::fs::read_to_string(guard_dir().join("expected.json")).unwrap())
            .unwrap();
    assert_eq!(keys(&got), keys(&want["findings"]));
}

#[test]
fn no_good_file_has_a_finding() {
    let (_, out, _) = run(&["check", ".", "--format", "json"]);
    let got: Value = serde_json::from_str(&out).unwrap();
    let good: Vec<_> = keys(&got)
        .into_iter()
        .filter(|(_, path, _, _)| path.contains("/good_"))
        .collect();
    assert!(good.is_empty(), "{good:?}");
}

#[test]
fn each_language_and_rule_has_three_bad_and_three_good_files() {
    for lang in ["python", "javascript", "typescript"] {
        for rule in [
            "C0", "C1", "C2", "C3", "C4", "C5", "C6", "C7", "C8", "C9", "C10",
        ] {
            let dir = guard_dir().join(lang).join(rule);
            let names: Vec<String> = std::fs::read_dir(&dir)
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            let bad = names.iter().filter(|n| n.starts_with("bad_")).count();
            let good = names.iter().filter(|n| n.starts_with("good_")).count();
            assert!(
                bad >= 3 && good >= 3,
                "{lang}/{rule}: {bad} bad, {good} good"
            );
        }
    }
}

#[test]
fn a_rerun_prints_the_same_bytes() {
    for format in ["text", "json", "sarif"] {
        assert_eq!(
            run(&["check", ".", "--format", format]),
            run(&["check", ".", "--format", format]),
            "{format}"
        );
    }
}

#[test]
fn a_clean_file_exits_0_and_a_missing_path_exits_2() {
    assert_eq!(run(&["check", "python/C1/good_1.py"]).0, 0);
    assert_eq!(run(&["check", "no/such/path"]).0, 2);
}
