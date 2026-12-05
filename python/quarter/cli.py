# SPDX-License-Identifier: Apache-2.0
"""quarter guard: hand the arguments to the quarter-guard binary and return its exit code.

In the full Quarter hub the quarter command carries every product; this repository ships only the
Quarter Guard handoff so the guard harness runs here unchanged. The binary is QUARTER_GUARD_BIN,
else quarter-guard beside the quarter command (an unpacked release works with no install), else
quarter-guard on PATH.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path


class BinaryMissing(Exception):
    """No quarter-guard binary was found."""


def find(name: str, setting: str) -> str:
    chosen = os.environ.get(setting)
    if chosen:
        return chosen
    here = Path(sys.argv[0]).resolve().parent
    beside = here / name
    if beside.is_file() and os.access(beside, os.X_OK):
        return str(beside)
    found = shutil.which(name)
    if found:
        return found
    raise BinaryMissing(f"{name} not found: looked at {setting}, in {here}, and on PATH")


def main(argv=None) -> int:
    args = list(sys.argv[1:] if argv is None else argv)
    if not args or args[0] != "guard":
        print("usage: quarter guard check PATH...", file=sys.stderr)
        return 2
    try:
        path = find("quarter-guard", "QUARTER_GUARD_BIN")
    except BinaryMissing as e:
        print(f"quarter: {e}", file=sys.stderr)
        return 2
    return subprocess.run([path, *args[1:]], check=False).returncode
