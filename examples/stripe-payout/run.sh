#!/bin/sh
# One real job: check a payout figure built from a Stripe report row.
# Runs quarter-guard on the bad file (expects the pinned findings) and the fixed file (expects none).
set -eu
here=$(dirname "$0")
guard=${QUARTER_GUARD_BIN:-quarter-guard}

got=$("$guard" check "$here/payout.py" || true)
want=$(cat "$here/expected.txt")
if [ "$got" != "$want" ]; then
  echo "unexpected output:" >&2
  printf '%s\n' "$got" >&2
  exit 1
fi

"$guard" check "$here/payout_fixed.py"   # exits 0: the fixed file is clean
echo "ok: payout.py flags C1 twice; payout_fixed.py is clean"
