"""Select the retail release to rebuild.

The tracked ledgers hold 1.80 addresses. 1.82 has the same data layout, seven
changed functions and a few functions placed elsewhere in .text, so
config/bulanci/1.82.json only lists those differences.

build_game.py builds 1.82 unless given --release 1.80. Everything else follows
the 1.80 ledgers, like the Ghidra database, unless BULANCI_RELEASE is set.
"""

from bisect import bisect_right
import json
import os
from pathlib import Path


CONFIG = Path(__file__).resolve().parents[1] / "config/bulanci"
LEDGER = "1.80"
DEFAULT = "1.82"
RELEASES = (LEDGER, DEFAULT)
NAME = os.environ.get("BULANCI_RELEASE", LEDGER)
if NAME not in RELEASES:
    raise ValueError(f"unknown release {NAME}, expected one of {', '.join(RELEASES)}")

_BASE = dict(image="orig/bulanci.exe",
             sha1="cab343aabc006a7ac8aef60901becb8bfd70d875",
             sha256="2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39",
             define=None, timestamp=0x44a4d775,  # 2006-06-30 07:49:09 UTC
             text_size=0x7dea5, shifts=[], moved=[], changed={})
INFO = _BASE if NAME == LEDGER else json.loads((CONFIG / (NAME + ".json")).read_text())
SUFFIX = "" if NAME == LEDGER else "-" + NAME
TEXT = range(0x401000, 0x47f000)
_starts = [int(va, 0) for va, _ in INFO["shifts"]]
_deltas = [0] + [delta for _, delta in INFO["shifts"]]
_moved = [(int(va, 0), size, int(target, 0)) for va, size, target in INFO["moved"]]
_changed = {int(va, 0): change for va, change in INFO["changed"].items()}


def address(va):
    """Translate a 1.80 VA. Only .text differs between the releases."""
    if va not in TEXT:
        return va
    for start, size, target in _moved:
        if start <= va < start + size:
            return va - start + target
    return va + _deltas[bisect_right(_starts, va)]


def _translate(value):
    if isinstance(value, str):
        return f"{address(int(value, 0)):#010x}"
    return address(value)


def convert(row):
    """Translate the addresses in one ledger row."""
    if NAME == LEDGER:
        return row
    row = dict(row)
    for key in ("va", "parent", "code", "data"):
        if key in row:
            row[key] = _translate(row[key])
    if "bindings" in row:
        row["bindings"] = {name: _translate(va) for name, va in row["bindings"].items()}
    return row


def records(path):
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.strip():
            yield convert(json.loads(line))


def functions(path):
    """Function rows, with the sizes and extra callees of the changed functions."""
    rows = [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines() if line.strip()]
    if _changed:
        number = lambda va: int(va, 0) if isinstance(va, str) else va
        symbols = {row["symbol"]: number(row["va"]) for row in rows}
        pending = dict(_changed)
        for row in rows:
            change = pending.pop(number(row["va"]), None)
            if change:
                row["size"] = change.get("size", row["size"])
                row["bindings"].update((name, symbols[name]) for name in change.get("bind", ()))
        if pending:
            raise ValueError(f"no function at {min(pending):#x} for {NAME}")
    return [convert(row) for row in rows]
