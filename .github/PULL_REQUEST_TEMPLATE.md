## What and why

What this changes, and the concrete need behind it.

## Checklist

- [ ] Smallest correct change, in the style of the files touched.
- [ ] Tests added or updated; a fix has a test that fails without it.
- [ ] `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --check` and the Python harness pass.
- [ ] `sh examples/run-all.sh` passes; a changed command updates its example.
- [ ] A user-visible change adds a CHANGELOG.md line.
- [ ] No new dependency without a reason above. No `unsafe`.
- [ ] Commit signed off (`git commit -s`).

## Note for reviewers

A change under `.github/` is a workflow change and gets Engineering-PM review. Pinned action
SHAs stay pinned (a bump updates the SHA and its version comment together, nothing looser).
