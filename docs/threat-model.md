# Quarter Guard: threat model and limits

Quarter Guard is a static checker. It reads source files you point it at, on your own machine, and prints findings. It makes no network calls, runs no model, and executes none of the code it reads.

## What it is

- A set of name-and-shape rules (C0 to C7) over the syntax tree of Python, JavaScript and TypeScript files, parsed with tree-sitter.
- Deterministic: the same inputs give byte-identical output in every format.

## What it is not

- Not a type checker, a prover, or a taint tracker. It does not follow values across files or functions.
- Not a security scanner. The rules are about money-integration correctness (floats, rounding, currency, business days, webhook duplicate and signature handling), not attacks, and the output uses integration wording only.

## Limits that are by design

- Rules key off names. An `amount`, `fee` or `total` field is seen; money hidden behind a generic name is not.
- Only `.py`, `.js` and `.ts` files are read. A file that is not valid UTF-8 is noted on stderr and not scanned (exit 1); it is not yet surfaced in JSON or SARIF.
- A finding is reported once per position; a higher-numbered rule wins at the same position.

## Handling of secrets

The tool hides key-shaped strings (for example `sk_live_...`) in the `match` line it prints, so a scanned file's secret is not echoed into logs or CI output. A case it misses is a security problem (see `SECURITY.md`).
