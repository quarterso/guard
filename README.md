# Quarter Guard

Check money code for integration mistakes, on your own machine. Static rules C0 to C10 for Python, JavaScript and TypeScript; no model, no network.

## Install

```sh
brew install quarterso/tap/quarter-guard
```

Homebrew on macOS (Apple silicon or Intel) or Linux x86_64. The formula downloads this repository's release archive and checks its SHA-256. Or download the archive for your system from the [latest release](https://github.com/quarterso/guard/releases/latest) and verify it (below), or build from source with `cargo build --locked`.

## Run it in 60 seconds

From the unpacked release archive or a clone of this repository (both carry `examples/`), run the bundled example job:

```sh
quarter-guard check examples/stripe-payout/payout.py
```

You should see exactly:

```
examples/stripe-payout/payout.py:3:14 C1 Money in a float. Fix: Read the amount as a Decimal and keep integer minor units. Source: https://docs.python.org/3/library/decimal.html
examples/stripe-payout/payout.py:4:11 C1 Money in a float. Fix: Read the amount as a Decimal and keep integer minor units. Source: https://docs.python.org/3/library/decimal.html
C1: 2
```

The amounts in `payout.py` are read through a float, which loses exact digits. The fixed version beside it, `payout_fixed.py`, reads them as `Decimal` and is clean (exit 0).

## Your own files

Point it at your source tree. It reads `.py`, `.js` and `.ts` files and reports each money-integration mistake with its fix and a source link.

```sh
quarter-guard check src/            # a folder, recursively
quarter-guard check app.py api.ts   # named files
quarter-guard check . --format json # machine-readable, beside the human output
```

### What it checks

| Rule | Name |
|---|---|
| C0 | Suppression without a reason |
| C1 | Money in a float |
| C2 | Rounding with no rule |
| C3 | A text amount turned into minor units through a float |
| C4 | An amount with no currency |
| C5 | Business days from local time or plain days |
| C6 | A payment webhook with no duplicate check |
| C7 | A payment webhook acted on before its signature is checked |
| C8 | A money move with no idempotency key |
| C9 | A currency conversion in a float or with no rate date |
| C10 | Money divided with the remainder dropped |

### The command

```
Usage: quarter-guard check [OPTIONS] [PATHS]...

Arguments:
  [PATHS]...  Files or folders to check

Options:
      --format <FORMAT>  Output format [default: text] [possible values: text, json, sarif]
      --rules <RULES>    Limit the check to these rule ids, comma-separated (for example C1,C2)
      --config <CONFIG>  Path to a guard.toml; otherwise guard.toml in the current folder is used if present
  -h, --help             Print help
```

A `guard.toml` in the folder you run from (or named with `--config`) can add amount names, exclude paths, and turn rules off. See `fixtures/guard-config/guard.toml` for the shape.

## What it answers, and what it refuses

- **Exit 0**: every file read cleanly and nothing fired. Your money code passed these rules.
- **Exit 1**: something to look at. One or more findings, or a file that could not be read as UTF-8 (noted on stderr).
- **Exit 2**: refused or misused. A path that does not exist, a `guard.toml` with an unknown key, or a bad flag. The message on stderr names what to send instead.

Output is deterministic: the same files give byte-identical output in every format, so a rerun or a CI diff is stable. `--format json` and `--format sarif` give machine-readable output beside the human text.

## Limits

- It checks **Python, JavaScript and TypeScript only**. Other languages are not read.
- It is a set of **static name-and-shape rules**, not a type checker or a prover. It catches the integration mistakes C0 to C10, not logic errors in your maths.
- **C8** sees an idempotency key passed in the same call (an argument or an options object). A key set by a wrapper or a client default elsewhere is not seen, so C8 may fire there; turn it off for that path in `guard.toml` or suppress it with a reason.
- **C9** fires on any conversion whose rate has no date or as-of beside it in the same function, even when the rate is exact. That is strict on purpose: an undated rate cannot be audited.
- **C10** looks for remainder handling (`divmod`, a remainder assigned, an allocate helper) in the same function only. Allocation done in a caller is not seen.
- The rules key off **names** (an `amount`/`fee`/`total` field, a `verify_signature` call). Code that hides money behind generic names (`x`, `data`) is not seen. The tricky-but-correct `good_*` fixtures under `fixtures/guard/` pin what must **not** fire; the `bad_*` fixtures pin what must. The full expected set is `fixtures/guard/expected.json` (109 findings), checked by `crates/quarter-guard/tests/fixtures.rs`.
- The four reviewer-found edge cases (C5 false negatives and false positives, byte-exact JSON `match`, and non-UTF-8 handling) are pinned by `crates/quarter-guard/tests/defects.rs`.

## Run it on every pull request

From release 0.3.2, add the action to a workflow. Findings show on the pull request as code scanning alerts, and the job fails while any
remain:

```yaml
name: guard
on: [pull_request]
permissions:
  contents: read
  security-events: write
jobs:
  guard:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: quarterso/guard@v0.3.2
        with:
          paths: src
```

It downloads the Quarter Guard release named by `version` (default the latest this action was tested with), checks its
SHA-256 against the release's SHA256SUMS and its build attestation, then runs `quarter-guard check --format sarif`.
Inputs: `paths` (default `.`), `rules` (for example `C1,C8`), `config` (a guard.toml), `version`, `upload-sarif`
(default `true`), `fail-on-findings` (default `true`). Outputs: `findings` (a count) and `sarif` (the file). Runs on
Linux x64 and macOS runners. Pin the action to a commit SHA if your policy asks for it.

Or before each commit, with [pre-commit](https://pre-commit.com) and quarter-guard on your PATH:

```yaml
repos:
  - repo: https://github.com/quarterso/guard
    rev: v0.3.2
    hooks:
      - id: quarter-guard
```

## Use it with the rest of Quarter

- **`quarter guard check ...`**: the Quarter hub command hands `guard` to this binary, so it runs the same from the hub or standalone.
- **Claude plugin**: the Quarter plugin's money skills cover the same ground (minor units, business days, payment webhooks) for writing the code in the first place. See the family page.

## Verify a download

Every release archive is listed in `SHA256SUMS` and carries a build attestation.

```sh
gh attestation verify quarter-guard-*.tar.gz --repo quarterso/guard
sha256sum -c SHA256SUMS
```

## Not done yet

- A **non-UTF-8 source file** is listed on stderr only (`not scanned: not UTF-8 <path>`), not yet in the JSON or SARIF output. SARIF `toolExecutionNotifications` for unscanned files will come later.

Part of the [Quarter](https://github.com/quarterso/quarter) family of open money tools.
