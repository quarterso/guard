# Contributing

Thanks for helping. Questions, ideas and "how do I" belong in [Discussions](https://github.com/quarterso/quarter/discussions).
Bugs and concrete feature requests are issues. Everyone here follows the [code of conduct](CODE_OF_CONDUCT.md).

Never attach a real bank file, account number or customer name to an issue or pull request. Use the synthetic files
in `fixtures/`, or make your own.

## Build and test

You need the Rust toolchain named in `rust-toolchain.toml` and, for the harness, `python3` (3.9 or later, standard library only). The crate builds on Linux and macOS.

Run all of these before you send a change. CI runs the same ones.

```sh
cargo build --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --check
python3 -I -W error::ResourceWarning -m unittest discover -s python/tests
sh examples/run-all.sh
```

Set `QUARTER_GUARD_BIN` to the built `quarter-guard` binary to run the Python harness against the real binary (CI does this); without it, the harness runs only the handoff test and skips the rest.

The Python lint job uses ruff, pinned by version and hash:

```sh
python3 -m pip install --require-hashes --only-binary :all: --no-deps -r python/requirements-lint.txt
ruff check python/
ruff format --check python/
```

## Code rules

- Smallest correct change, in the style of the file you are in.
- Tests with every change. A fix comes with a test that fails without it.
- Comments are one line and say why, not what. Name things so that most code needs none.
- No dead code, no commented-out code, no unused parameters, no code for a need nobody has yet.
- No `unsafe`. The workspace forbids it.
- No new dependency without a reason in the pull request.
- Each example in `examples/` checks its own output; CI runs them all. A changed command updates its example.
- A user-visible change adds a line to CHANGELOG.md, written so someone could share it.
- Plain, short sentences in docs and error messages. An error says what was wrong and what to send instead.

## Sign-off

This project uses the Developer Certificate of Origin (https://developercertificate.org) and has no contributor license agreement. Sign off every commit:

```sh
git commit -s
```

That adds a `Signed-off-by` line with your name and email address. By adding it you state that you wrote the change or have the right to submit it under the Apache License 2.0.

## Security problems

Do not open a public issue. See `SECURITY.md`.
