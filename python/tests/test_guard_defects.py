# SPDX-License-Identifier: Apache-2.0
"""Regression tests for the four Lane C Guard defects the reviewer (Quarter) found.

Each test is written to FAIL on cff44a4 (before any fix) for the defect's own reason, and to pass
once the fix lands. Fixtures live in fixtures/guard-defects so the frozen fixtures/guard set and
its expected.json are untouched. Like the rest of the guard harness, these run the real binary and
are skipped when QUARTER_GUARD_BIN is not set.
"""

import json
import os
import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
QUARTER = ROOT / "python" / "bin" / "quarter"
DEFECTS = "fixtures/guard-defects"


@unittest.skipUnless(os.environ.get("QUARTER_GUARD_BIN"), "QUARTER_GUARD_BIN is not set")
class Defects(unittest.TestCase):
    def guard(self, *args):
        done = subprocess.run(
            [sys.executable, "-I", str(QUARTER), "guard", "check", *[str(a) for a in args]],
            cwd=ROOT,
            capture_output=True,
            text=True,
            timeout=120,
            check=False,
        )
        return done.returncode, done.stdout, done.stderr

    def c5(self, path):
        code, out, err = self.guard(path, "--format", "json")
        self.assertIn(code, (0, 1), err)
        return [f for f in json.loads(out) if f["rule"] == "C5"]

    # ---- Defect 1a: C5 false negatives. Each MUST fire C5. ----

    def test_1a_datetime_datetime_now_fires_c5(self):
        self.assertEqual(len(self.c5(f"{DEFECTS}/c5_firenegative/settlement_datetime.py")), 1)

    def test_1a_datetime_date_today_fires_c5(self):
        self.assertEqual(len(self.c5(f"{DEFECTS}/c5_firenegative/arrival_date.py")), 1)

    def test_1a_aliased_dt_datetime_now_fires_c5(self):
        self.assertEqual(len(self.c5(f"{DEFECTS}/c5_firenegative/aliased_dt.py")), 1)

    # ---- Defect 1b: C5 false positives. A single-day timedelta step MUST NOT fire. ----

    def test_1b_timedelta_minus_one_does_not_fire(self):
        code, out, _ = self.guard(f"{DEFECTS}/c5_falsepositive/minus_one.py", "--format", "json")
        self.assertEqual(json.loads(out), [])
        self.assertEqual(code, 0)

    def test_1b_timedelta_conditional_one_does_not_fire(self):
        code, out, _ = self.guard(f"{DEFECTS}/c5_falsepositive/conditional.py", "--format", "json")
        self.assertEqual(json.loads(out), [])
        self.assertEqual(code, 0)

    def test_1b_timedelta_plus_one_does_not_fire(self):
        code, out, _ = self.guard(f"{DEFECTS}/c5_falsepositive/plus_one.py", "--format", "json")
        self.assertEqual(json.loads(out), [])
        self.assertEqual(code, 0)

    # ---- Defect 1b anchor: the exemption must not widen to a two-day jump. ----

    def test_1b_timedelta_minus_two_still_fires(self):
        self.assertEqual(len(self.c5(f"{DEFECTS}/c5_anchor/minus_two.py")), 1)

    # ---- Defect 2: the JSON `match` field must carry the source bytes verbatim. ----

    def test_2_json_match_is_byte_for_byte(self):
        path = f"{DEFECTS}/mojibake/cafe_total.py"
        _, out, _ = self.guard(path, "--format", "json")
        found = [f for f in json.loads(out) if f["path"] == path]
        self.assertEqual(len(found), 1, out)
        got = found[0]["match"]
        want = (ROOT / path).read_text(encoding="utf-8").splitlines()[1]
        self.assertEqual(got, want)
        self.assertIn("café_total", got)
        self.assertNotIn("cafÃ©", got)

    # ---- Defect 3: a non-UTF-8 source file must be noted, not silently skipped. ----
    # Chosen convention (reported to Quarter): note "not scanned: not UTF-8" naming the file,
    # surfaced on stderr with the existing `quarter-guard:` prefix for every format, exit code 1.
    # Exit 1 is "something to look at"; exit 2 ("refused or could not run") stays for real misuse
    # only (bad path, bad config, bad flags), so one stray Latin-1 file does not fake a CI crash.

    def test_3_non_utf8_is_noted_not_skipped(self):
        for fmt in ("text", "json", "sarif"):
            code, _out, err = self.guard(f"{DEFECTS}/nonutf8", "--format", fmt)
            self.assertIn("not scanned: not UTF-8", err, f"{fmt}: {err!r}")
            self.assertIn("latin1_amount.py", err, f"{fmt}: {err!r}")
            self.assertEqual(code, 1, f"{fmt}: {err!r}")

    def test_3_unscanned_alone_has_empty_report(self):
        code, out, err = self.guard(f"{DEFECTS}/nonutf8", "--format", "json")
        self.assertEqual(code, 1, err)
        self.assertIn("not scanned: not UTF-8", err, err)
        self.assertEqual(json.loads(out), [])

    def test_3_findings_and_unscanned_both_surface(self):
        cafe = f"{DEFECTS}/mojibake/cafe_total.py"
        code, out, err = self.guard(cafe, f"{DEFECTS}/nonutf8", "--format", "json")
        self.assertEqual(code, 1, err)
        self.assertIn("not scanned: not UTF-8", err, err)
        self.assertIn("latin1_amount.py", err, err)
        self.assertTrue([f for f in json.loads(out) if f["path"] == cafe], out)

    def test_3_bad_path_still_exits_2(self):
        code, _out, err = self.guard(f"{DEFECTS}/does-not-exist", "--format", "json")
        self.assertEqual(code, 2, err)


if __name__ == "__main__":
    unittest.main()
