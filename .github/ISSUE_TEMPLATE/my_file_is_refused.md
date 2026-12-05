---
name: My file is refused
about: Quarter Guard refused a file (exit 2) or would not scan it
title: ""
labels: refused
---

Quarter Guard reads `.py`, `.js` and `.ts` source. If it refused a file (exit 2) or
skipped it, tell us so we can fix the message or the rule.

**The language and the command**
For example: Python, `quarter-guard check app/billing.py`.

**What it printed**
The message on stderr, verbatim.

**A redacted sample**
The smallest snippet that triggers it. Strip anything sensitive first: no real account
numbers, API keys, tokens or customer data. Replace them with obvious placeholders.

```
# redacted sample here
```

**What you expected** (a finding, no finding, or a clearer message)
