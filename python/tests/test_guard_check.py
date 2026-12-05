# SPDX-License-Identifier: Apache-2.0
"""Quarter Guard, `quarter guard check`, written from the F4 spec before the code: the output in its three formats,
the exit codes, suppressions, the config and byte-identical reruns, against the findings worked out by hand in
fixtures/guard/expected.json.

`quarter guard ...` hands its arguments to the quarter-guard binary (QUARTER_GUARD_BIN, else beside the quarter
command, else PATH), as `quarter ingest` does. The handoff test runs everywhere. The rest runs the real binary and is
skipped when QUARTER_GUARD_BIN is not set (CI and the laptop set it).
"""

import json
import os
import re
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from quarter import cli

ROOT = Path(__file__).resolve().parents[2]
QUARTER = ROOT / "python" / "bin" / "quarter"
GUARD = ROOT / "fixtures" / "guard"
CONFIG = ROOT / "fixtures" / "guard-config"
EXPECTED = json.loads((GUARD / "expected.json").read_text(encoding="utf-8"))["findings"]
RULES = ["C0", "C1", "C2", "C3", "C4", "C5", "C6", "C7", "C8", "C9", "C10"]
KEYS = {"rule", "path", "line", "column", "match", "fix", "source"}
# Money-integration correctness only (D661): no rule or finding text reads as a security finding.
NOT_SAID = re.compile(r"attack|exploit|vulnerab|malicious|severity|threat|breach|forg|spoof|hacker|cve-", re.IGNORECASE)
TEXT_LINE = re.compile(
    r"^(?P<path>[^:\s]+):(?P<line>\d+):(?P<column>\d+) (?P<rule>C\d+) (?P<name>[^.]+)\. Fix: .+\. Source: https://\S+$"
)


def key(f):
    return (f["rule"], f["path"], int(f["line"]), int(f["column"]))


class Handoff(unittest.TestCase):
    """Runs on any machine: the quarter command hands `guard` to the quarter-guard binary."""

    def test_guard_hands_off_to_quarter_guard(self):
        with tempfile.TemporaryDirectory() as tmp:
            b = Path(tmp) / "quarter-guard"
            b.write_text(
                f"#!{sys.executable}\nimport sys\nopen(sys.argv[0] + '.args', 'w').write(' '.join(sys.argv[1:]))\n"
                "sys.exit(1)\n"
            )
            b.chmod(b.stat().st_mode | stat.S_IXUSR)
            with mock.patch.dict(os.environ, {"QUARTER_GUARD_BIN": str(b)}):
                self.assertEqual(cli.main(["guard", "check", "src", "--format", "json"]), 1)
            self.assertEqual(Path(str(b) + ".args").read_text(), "check src --format json")


@unittest.skipUnless(os.environ.get("QUARTER_GUARD_BIN"), "QUARTER_GUARD_BIN is not set")
class RealBinary(unittest.TestCase):
    def guard(self, *args, cwd=GUARD):
        done = subprocess.run(
            [sys.executable, "-I", str(QUARTER), "guard", "check", *[str(a) for a in args]],
            cwd=cwd,
            capture_output=True,
            text=True,
            timeout=120,
            check=False,
        )
        return done.returncode, done.stdout, done.stderr

    def test_json_holds_every_expected_finding_and_nothing_else(self):
        code, out, err = self.guard(".", "--format", "json")
        self.assertEqual(code, 1, err)
        got = json.loads(out)
        self.assertEqual([key(f) for f in got], [key(f) for f in EXPECTED])
        for f in got:
            self.assertEqual(set(f), KEYS, f)
            self.assertTrue(f["match"].strip() and "\n" not in f["match"], f)
            self.assertTrue(f["fix"].strip(), f)
            self.assertTrue(f["source"].startswith("https://"), f)
        self.assertEqual(got, sorted(got, key=lambda f: (f["path"], f["line"], f["column"], f["rule"])))

    def test_no_good_file_has_a_finding(self):
        code, out, _ = self.guard(".", "--format", "json")
        self.assertEqual(code, 1)
        self.assertEqual([f["path"] for f in json.loads(out) if "/good_" in f["path"]], [])

    def test_text_is_one_line_per_finding_then_a_count_per_rule(self):
        code, out, _ = self.guard(".")
        self.assertEqual(code, 1)
        lines = out.splitlines()
        found = [TEXT_LINE.match(x) for x in lines[: len(EXPECTED)]]
        self.assertTrue(all(found), [x for x, m in zip(lines, found) if not m][:3])
        self.assertEqual([key(m.groupdict()) for m in found], [key(f) for f in EXPECTED])
        counts = {r: sum(f["rule"] == r for f in EXPECTED) for r in RULES}
        self.assertEqual(lines[len(EXPECTED) :], [f"{r}: {n}" for r, n in counts.items() if n])

    def test_sarif_is_2_1_0_with_every_rule_and_warning_level_only(self):
        code, out, _ = self.guard(".", "--format", "sarif")
        self.assertEqual(code, 1)
        doc = json.loads(out)
        self.assertEqual(doc["version"], "2.1.0")
        self.assertIn("sarif", doc["$schema"])
        [run] = doc["runs"]
        driver = run["tool"]["driver"]
        self.assertEqual(driver["name"], "quarter-guard")
        self.assertEqual([r["id"] for r in driver["rules"]], RULES)
        for r in driver["rules"]:
            self.assertTrue(r["name"] and r["shortDescription"]["text"] and r["help"]["text"], r["id"])
            self.assertTrue(r["helpUri"].startswith("https://"), r["id"])
            self.assertNotIn("security-severity", json.dumps(r))
        got = []
        for res in run["results"]:
            self.assertEqual(res["level"], "warning")
            self.assertTrue(res["message"]["text"])
            loc = res["locations"][0]["physicalLocation"]
            got.append(
                (
                    res["ruleId"],
                    loc["artifactLocation"]["uri"],
                    loc["region"]["startLine"],
                    loc["region"]["startColumn"],
                )
            )
        self.assertEqual(got, [key(f) for f in EXPECTED])

    def test_reruns_are_byte_identical_in_every_format(self):
        for fmt in ("text", "json", "sarif"):
            first, second = self.guard(".", "--format", fmt), self.guard(".", "--format", fmt)
            self.assertEqual(first, second, fmt)

    def test_rule_and_finding_texts_use_integration_words_only(self):
        _, sarif, _ = self.guard(".", "--format", "sarif")
        _, text, _ = self.guard(".")
        for blob in (sarif, text):
            self.assertIsNone(NOT_SAID.search(blob), NOT_SAID.search(blob))

    def test_exit_codes(self):
        self.assertEqual(self.guard("python/C1/good_1.py")[0], 0)
        self.assertEqual(self.guard("python/C1/bad_1.py")[0], 1)
        code, _, err = self.guard("no/such/path")
        self.assertEqual(code, 2)
        self.assertIn("no/such/path", err)
        code, _, err = self.guard(".", "--format", "xml")
        self.assertEqual(code, 2, err)

    def test_rules_limits_the_check(self):
        code, out, _ = self.guard(".", "--format", "json", "--rules", "C1,C2")
        self.assertEqual(code, 1)
        want = [key(f) for f in EXPECTED if f["rule"] in ("C1", "C2")]
        self.assertEqual([key(f) for f in json.loads(out)], want)
        self.assertEqual(self.guard(".", "--rules", "C11")[0], 2)  # not a rule (C0 to C10 are)

    def test_the_config_in_the_current_folder_adds_names_leaves_out_paths_and_turns_rules_off(self):
        code, out, err = self.guard(".", "--format", "json", cwd=CONFIG)
        self.assertEqual(code, 1, err)
        self.assertEqual([key(f) for f in json.loads(out)], [("C1", "app/policy.py", 2, 15)])
        code, out, _ = self.guard("fixtures/guard-config", "--format", "json", cwd=ROOT)  # no guard.toml here
        self.assertEqual(
            [key(f) for f in json.loads(out)],
            [
                ("C5", "fixtures/guard-config/app/arrival.py", 5, 12),
                ("C1", "fixtures/guard-config/vendor/lib.py", 2, 13),
            ],
        )

    def test_a_config_with_an_unknown_key_is_refused(self):
        code, _, err = self.guard(".", "--config", "bad.toml", cwd=CONFIG)
        self.assertEqual(code, 2)
        self.assertIn("colour", err)

    def test_a_key_like_string_is_never_printed(self):
        # Built at run time, so no key-shaped string sits in the repository.
        secret = "sk_" + "live_" + "Q" * 24
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "charge.py").write_text(f'def charge(lookup):\n    total = float(lookup("{secret}"))\n')
            outs = [self.guard("charge.py", "--format", fmt, cwd=tmp) for fmt in ("text", "json", "sarif")]
        for code, out, err in outs:
            self.assertEqual(code, 1, err)
            self.assertNotIn("Q" * 24, out + err)


if __name__ == "__main__":
    unittest.main()
