# Changelog

Changes to Quarter Guard are listed here. Versions follow semantic versioning. While the version is below 1.0.0, a minor version may change the public interface.

## Unreleased

- Cargo.lock: serde, serde_core and serde_derive move from 1.0.229, which was yanked, to 1.0.230. No code
  change; cargo-deny refused the yanked versions.

- **serde_json 1.0.157, for RUSTSEC-2026-0649.** Deserializing a `RawValue` from a `Map` skipped JSON validation. Quarter Guard never builds a `RawValue`, so no output changes; the dependency check fails on the advisory, so the lock moves.

## 0.3.3 (2026-12-07)

- **C1 finds money turned into a float inside an expression.** `float(order.total) * 0.08` (Python) and
  `parseFloat(order.total) * 0.08` (JavaScript, TypeScript) are now C1: the call is reported when its one argument
  names money (`amount`, `order.total`, `row["price"]`), wherever the result goes. Before, C1 fired only when the float
  was assigned straight to a money-named variable, so `float(amount) * 1.08` passed. A call already reported by that
  rule is not reported twice, and a float inside a C3 (money times 100) stays C3 only. `float(count)` and other
  names that are not money stay quiet.

## 0.3.2 (2026-12-05)

- **A GitHub Action and a pre-commit hook.** `action.yml` installs a Quarter Guard release (checksum against SHA256SUMS
  and build attestation verified), runs `check --format sarif`, uploads the findings to code scanning so they show on
  the pull request, and fails the job while any remain (`fail-on-findings`). `.pre-commit-hooks.yaml` runs
  `quarter-guard check` on staged Python, JavaScript and TypeScript files. CI runs the action from each commit on the
  examples and checks both outcomes.

## 0.3.1 (2026-12-04)

- **Three more money rules, C8 to C10, for Python, JavaScript and TypeScript**, spec-first (`docs/guard-rules-c8-c10.md`) with fixtures placed by hand: a money move (refund, payout, transfer, payment) created with no idempotency key (C8), a currency conversion held in a float or with no as-of date for its rate (C9), and an amount divided across a count with the remainder dropped (C10). Each finding carries its one-line fix and a source URL. 58 new fixture files and 27 new hand-placed findings in `fixtures/guard/expected.json` (now 109); `--rules` accepts `C8` to `C10`; the suppression parser now reads two-digit rule ids (`C10`). False-positive limits for each rule are written in the spec.
- **Split out of the Quarter monorepo into its own repository, `quarterso/guard`, with history.** Quarter Guard was developed on the `f4-guard-main` branch of `quarterso/quarter` (it was never merged into that repository's main line); this repository carries that branch's guard commits. The Quarter hub keeps the `guard` handoff in its `quarter` command.

## 0.3.0 (2026-12-04)

The Quarter Guard rule engine and its fixture corpus, spec first.

- **Rules C0 to C7 for Python, JavaScript and TypeScript**, with no model and no network: money in a float (C1), rounding with no rule (C2), a text amount through a float (C3), an amount with no currency (C4), business days from local time or plain days (C5), a webhook with no duplicate check (C6) or acted on before its signature is checked (C7), and a suppression without a reason (C0).
- **161 fixture files and 82 findings placed by hand** in `fixtures/guard/expected.json` (at least three bad and three tricky-but-correct good files per rule and language), with the Rust fixture test and the Python harness (text, JSON and SARIF output, exit codes, config, suppression, byte-identical reruns, and key hiding) written from the F4 spec before the code.
- **A `guard.toml` config fixture** (`fixtures/guard-config/`): add amount names, exclude paths, turn rules off.
- **Four reviewer-found defects fixed**, each with a regression test in `crates/quarter-guard/tests/defects.rs` and `python/tests/test_guard_defects.py`:
  - C5 now fires on `datetime.datetime.now()`, `date.today()` and aliased `datetime` in settlement/arrival functions (false negatives).
  - C5 no longer fires on a single-day `timedelta` step, while a two-day jump still fires (false positives, with an anchor).
  - The JSON `match` field carries the source bytes verbatim (byte-for-byte, including non-ASCII).
  - A non-UTF-8 source file is noted on stderr (`not scanned: not UTF-8`) with exit 1, not silently skipped; a real misuse still exits 2.

## Before the split

Earlier history, including the product rename to Quarter Guard, is in the Quarter monorepo changelog: https://github.com/quarterso/quarter/blob/main/CHANGELOG.md
