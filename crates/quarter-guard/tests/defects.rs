// SPDX-License-Identifier: Apache-2.0
//! Regression tests pinning the four Lane C Guard defects the reviewer (Quarter) found.
//! Each test is written to fail on cff44a4 (before any fix) for the defect's own reason, and
//! to pass once the fix lands. Fixtures live in fixtures/guard-defects so the frozen
//! fixtures/guard + expected.json set is left untouched.
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Run `quarter-guard check <args>` from the repo root. Returns (exit code, stdout, stderr).
fn run(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_quarter-guard"))
        .args(args)
        .current_dir(repo_root())
        .output()
        .unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn findings(path: &str) -> Vec<Value> {
    let (_, out, err) = run(&["check", path, "--format", "json"]);
    serde_json::from_str::<Value>(&out)
        .unwrap_or_else(|e| panic!("not json ({e}): stdout={out:?} stderr={err:?}"))
        .as_array()
        .unwrap()
        .clone()
}

fn c5_count(path: &str) -> usize {
    findings(path).iter().filter(|f| f["rule"] == "C5").count()
}

// ---- Defect 1a: C5 false negatives. Each MUST fire C5. ----

#[test]
fn defect_1a_datetime_datetime_now_fires_c5() {
    assert_eq!(
        c5_count("fixtures/guard-defects/c5_firenegative/settlement_datetime.py"),
        1,
        "datetime.datetime.now() in a settlement function must fire C5"
    );
}

#[test]
fn defect_1a_datetime_date_today_fires_c5() {
    assert_eq!(
        c5_count("fixtures/guard-defects/c5_firenegative/arrival_date.py"),
        1,
        "datetime.date.today() in an arrival function must fire C5"
    );
}

#[test]
fn defect_1a_aliased_dt_datetime_now_fires_c5() {
    assert_eq!(
        c5_count("fixtures/guard-defects/c5_firenegative/aliased_dt.py"),
        1,
        "dt.datetime.now() (import datetime as dt) in a settlement function must fire C5"
    );
}

// ---- Defect 1b: C5 false positives. A single-day timedelta step MUST NOT fire. ----

#[test]
fn defect_1b_timedelta_minus_one_does_not_fire() {
    assert_eq!(
        findings("fixtures/guard-defects/c5_falsepositive/minus_one.py"),
        Vec::<Value>::new(),
        "timedelta(days=-1) must not fire C5"
    );
}

#[test]
fn defect_1b_timedelta_conditional_one_does_not_fire() {
    assert_eq!(
        findings("fixtures/guard-defects/c5_falsepositive/conditional.py"),
        Vec::<Value>::new(),
        "timedelta(days=1 if forward else -1) must not fire C5"
    );
}

#[test]
fn defect_1b_timedelta_plus_one_does_not_fire() {
    assert_eq!(
        findings("fixtures/guard-defects/c5_falsepositive/plus_one.py"),
        Vec::<Value>::new(),
        "timedelta(days=+1) must not fire C5"
    );
}

// ---- Defect 1b anchor: the exemption must not widen to a two-day jump. ----

#[test]
fn defect_1b_timedelta_minus_two_still_fires() {
    assert_eq!(
        c5_count("fixtures/guard-defects/c5_anchor/minus_two.py"),
        1,
        "timedelta(days=-2) is not a single-day step and must still fire C5"
    );
}

// ---- Defect 2: the JSON `match` field must carry the source bytes verbatim. ----

#[test]
fn defect_2_json_match_is_byte_for_byte() {
    let path = "fixtures/guard-defects/mojibake/cafe_total.py";
    let fs = findings(path);
    let finding = fs
        .iter()
        .find(|f| f["path"] == path)
        .unwrap_or_else(|| panic!("expected a finding on {path}, got {fs:?}"));
    let got = finding["match"].as_str().unwrap();

    // The exact source line the finding sits on (line 2), read back from disk.
    let src = std::fs::read_to_string(repo_root().join(path)).unwrap();
    let want = src.lines().nth(1).unwrap();

    assert_eq!(
        got, want,
        "JSON match must equal the source line byte-for-byte"
    );
    assert!(
        got.contains("café_total"),
        "match should contain café_total, got {got:?}"
    );
    assert!(
        !got.contains("cafÃ©"),
        "match must not be mojibake, got {got:?}"
    );
}

// ---- Defect 3: a non-UTF-8 source file must be noted, not silently skipped. ----
//
// Convention chosen by the test writer (reported to Quarter):
//   note text: "not scanned: not UTF-8", carrying the file's display path
//   surfaced on stderr with the existing `quarter-guard:` problem prefix (the only
//   problem channel the tool has today), for every output format
//   exit code: 1 (the tool's "something to look at" code). An unscanned file is not a
//   misuse of the tool, so it must NOT raise exit 2: exit 2 is "refused or could not run"
//   and is reserved for a bad path, bad config or bad flags. Raising it for one stray
//   Latin-1 file would turn an otherwise healthy CI run into a fake crash.

#[test]
fn defect_3_non_utf8_is_noted_not_skipped() {
    for format in ["text", "json", "sarif"] {
        let (code, _out, err) = run(&[
            "check",
            "fixtures/guard-defects/nonutf8",
            "--format",
            format,
        ]);
        assert!(
            err.contains("not scanned: not UTF-8"),
            "{format}: expected a 'not scanned: not UTF-8' note on stderr, got {err:?}"
        );
        assert!(
            err.contains("latin1_amount.py"),
            "{format}: the note must name the file, got {err:?}"
        );
        assert_eq!(
            code, 1,
            "{format}: an unscanned file is something to look at (exit 1), not a misuse (exit 2)"
        );
    }
}

// An unscanned file ALONE still produces a clean, empty report on stdout: the note lives on
// stderr only, so the JSON report is an empty array and the run exits 1.
#[test]
fn defect_3_unscanned_alone_has_empty_report() {
    let (code, out, err) = run(&[
        "check",
        "fixtures/guard-defects/nonutf8",
        "--format",
        "json",
    ]);
    assert_eq!(
        code, 1,
        "an unscanned file alone exits 1, got stderr {err:?}"
    );
    assert!(
        err.contains("not scanned: not UTF-8"),
        "the note must still be on stderr, got {err:?}"
    );
    let parsed: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        parsed.as_array().unwrap().len(),
        0,
        "the report must show no findings, got {out:?}"
    );
}

// Findings AND an unscanned file in the same run: the exit code stays 1, the findings are on
// stdout and the note is on stderr. The unscanned file neither hides the findings nor escalates
// the exit code.
#[test]
fn defect_3_findings_and_unscanned_both_surface() {
    let cafe = "fixtures/guard-defects/mojibake/cafe_total.py";
    let (code, out, err) = run(&[
        "check",
        cafe,
        "fixtures/guard-defects/nonutf8",
        "--format",
        "json",
    ]);
    assert_eq!(
        code, 1,
        "findings plus an unscanned file still exit 1, got stderr {err:?}"
    );
    assert!(
        err.contains("not scanned: not UTF-8") && err.contains("latin1_amount.py"),
        "the note must still be on stderr, got {err:?}"
    );
    let parsed: Value = serde_json::from_str(&out).unwrap();
    assert!(
        parsed.as_array().unwrap().iter().any(|f| f["path"] == cafe),
        "the café finding must still appear on stdout, got {out:?}"
    );
}

// Exit 2 stays for real misuse only: a path that does not exist (like a bad config or bad flags)
// still fails the run outright, so the unscanned-file path above cannot be confused with it.
#[test]
fn defect_3_bad_path_still_exits_2() {
    let (code, _out, err) = run(&[
        "check",
        "fixtures/guard-defects/does-not-exist",
        "--format",
        "json",
    ]);
    assert_eq!(
        code, 2,
        "a missing path is misuse and must exit 2, got stderr {err:?}"
    );
}
