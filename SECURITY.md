# Security policy

No independent security review of this code has been done. Quarter Guard reads source files on your own machine and makes no network calls.

## Reporting a problem

Send an email to hello@quarterfi.com with the word Security in the subject. Please do not open a public issue for a problem that could put someone at risk.

Say what you found, the commit you tested, and the smallest input or steps that show it. A failing test is the most useful report.

There is no bug bounty. We do not promise a response time.

## In scope

- A crafted source file that makes `quarter-guard` read or write outside the paths it was given, hang, or crash instead of reporting.
- A finding whose printed `match` line or message leaks a secret-shaped string from the scanned file (the tool hides key-shaped strings; a case it misses is in scope).
- Non-deterministic output: the same files giving different bytes across runs.

## Out of scope

- The limits listed in the README under "Limits", such as rules keying off names and what the static rules do not catch.
- A missed real-world mistake that does not match a C0 to C7 rule: that is a feature request, not a security problem.
- Problems in dependencies. Report those to their maintainers; tell us too if they change what this code can promise.

## Supported versions

Only the latest commit on the main branch. There is no released version yet.
