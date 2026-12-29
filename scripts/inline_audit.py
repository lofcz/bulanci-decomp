"""Compare VC8 /Ob1 and /Ob2 on complete units using the same PE bindings.

python scripts/inline_audit.py [--live] [CGame CDSApp ...]

Only direct calls and tail transfers backed by REL32 relocations in a
byte-exact section count as call-site evidence. A changed section by itself
does not identify the cause of the change.
"""

import argparse
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import struct
import subprocess
import tempfile

import check_matches as check
import match_leaf as leaf


def compare(source, rows):
    results = {}
    with tempfile.TemporaryFile() as log:
        for level in (1, 2):
            obj = leaf.compile_unit(leaf.ROOT / source, inline_level=level, log=log)
            current = results[level] = {}
            for va, row in rows.items():
                calls = {}
                try:
                    _, code = leaf.function(obj, va, row["symbol"], row["bindings"], calls=calls)
                except (ValueError, KeyError, struct.error):
                    continue
                if code == leaf.original(va, row["size"]):
                    current[va] = calls
    return results


def audit(item):
    source, rows = item
    name = Path(source).stem
    try:
        result = compare(source, rows)
    except (OSError, subprocess.CalledProcessError) as error:
        return name, None, [str(error)]
    counts = [len(result[level]) for level in (1, 2)]
    details = []
    for level in (1, 2):
        for va in sorted(result[level].keys() - result[3 - level].keys()):
            calls = " ".join(f"{site:x}->{target:x}" for site, target in result[level][va].items())
            details.append(f"  {va:#010x} /Ob{level} only  {calls}".rstrip())
    return name, counts, details


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--live", action="store_true", help="include build/*.matches")
    parser.add_argument("--jobs", type=int, default=2)
    parser.add_argument("units", nargs="*", help="unit names without extensions")
    args = parser.parse_args()
    entries = check.submissions(args.live)
    units = defaultdict(dict)
    for va, row in entries.items():
        if not args.units or Path(row["source"]).stem in args.units:
            units[row["source"]][va] = row
    missing = set(args.units) - {Path(source).stem for source in units}
    if missing or not units:
        parser.error("no submissions for " + ", ".join(sorted(missing or {"any unit"})))
    failed = 0
    totals = [0, 0]
    with ThreadPoolExecutor(args.jobs) as pool:
        for name, counts, details in pool.map(audit, sorted(units.items())):
            if counts is None:
                failed += 1
                print(name, "compile failed")
            else:
                totals = [a + b for a, b in zip(totals, counts)]
                print(f"{name}  /Ob1 {counts[0]}  /Ob2 {counts[1]}")
            for line in details:
                print(line)
    print(f"{len(units)} units, {failed} compile failures, /Ob1 {totals[0]}, /Ob2 {totals[1]} exact")
    return int(bool(failed))


if __name__ == "__main__":
    raise SystemExit(main())
