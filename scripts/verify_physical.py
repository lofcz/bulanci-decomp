"""Report uncovered file-backed executable spans as TSV. End addresses are exclusive.

Run python scripts/verify_physical.py --live --review build/review-blocks.jsonl
to include local submissions and optional Ghidra hints. Evidence never earns credit.
"""
import argparse
from bisect import bisect_left, bisect_right
from collections import Counter
import csv
import json
from pathlib import Path
import sys

import check_image_handlers
import check_matches
import image_ranges
from progress_server import executable_coverage
import verify_crt
import verify_eh
import verify_rtti
import verify_sdk


EXECUTE = 0x20000000


def proofs(passed, objects):
    """Use only complete unit matches and independently verified sections."""
    engine = verify_eh.engine_rows(passed)
    reserved = list(passed.values())
    rt = verify_rtti.verify_all(engine, objects, reserved=reserved)
    eh = verify_eh.verify_all(engine, objects, rt["table_bindings"])
    reserved.extend(rt["sections"])
    reserved.extend(eh["sections"])
    cleanups = check_image_handlers.code_sections(passed, objects, reserved)
    reserved.extend(cleanups)
    crt = verify_crt.verify_all(reserved)
    reserved.extend(crt["sections"])
    sdk = verify_sdk.verify_all(reserved)
    groups = {"units": list(passed.values()), "rtti": rt["sections"], "eh": eh["sections"],
              "jpeg_cleanups": cleanups, "crt": crt["sections"], "sdk": sdk["sections"]}
    return groups, eh["summary"]["statuses"]


def partition(pe, groups):
    """Reject overlaps or partial sections before computing any complements."""
    ranges = []
    for group, rows in groups.items():
        for row in rows:
            start = check_matches.number(row["va"])
            end = start + row["size"]
            if not any(lo <= start < end <= hi for lo, hi, _, _ in pe.sections):
                raise ValueError(f"unmapped {group} range at {start:#x}")
            ranges.append((start, end, group))
    ranges.sort()
    for prev, cur in zip(ranges, ranges[1:]):
        if cur[0] < prev[1]:
            raise ValueError(f"overlapping proofs at {cur[0]:#x}")

    covered = Counter()
    gaps = []
    for lo, hi, _, flags in pe.sections:
        if not flags & EXECUTE:
            continue
        cursor = lo
        for start, end, group in ranges:
            if lo <= start < hi:
                if cursor < start:
                    gaps.append((cursor, start))
                covered[group] += end - start
                cursor = end
        if cursor < hi:
            gaps.append((cursor, hi))
    metric = executable_coverage(pe.sections, [(a, b) for a, b, _ in ranges])
    if (metric["verified"] != sum(covered.values()) or
            metric["total"] - metric["verified"] != sum(b - a for a, b in gaps)):
        raise ValueError("span totals disagree with executable coverage")
    return covered, gaps


def evidence(pe, infos, review):
    """Metadata supplies entry points only. Review ranges are inclusive in the export."""
    hints = {}
    if review:
        with review.open() as stream:
            for row in map(json.loads, stream):
                for start, last in row["ranges"]:
                    pe.read(start, last + 1 - start, code=True)
                    hints[start] = f"review {row['entry']:#x} {row['name']} through {last:#x}"
    for info in infos:
        for action in info["unwindMap"]:
            if action["action"]:
                hints[action["action"]] = "unwind target"
        for block in info["tryMap"]:
            for handler in block["handlers"]:
                hints[handler["addressOfHandler"]] = "catch target"
    return hints


def image_hints(gaps, hints, bodies):
    """Label whole unverified bodies only. Never cover bytes or bridge a proof."""
    starts = sorted(hints)
    addresses = sorted(bodies)
    for lo, hi in gaps:
        for va in addresses[bisect_left(addresses, lo):bisect_left(addresses, hi)]:
            end, unit, name = bodies[va]
            if end > hi:
                continue
            for entry in starts[bisect_right(starts, va):bisect_left(starts, end)]:
                del hints[entry]
            hints[va] = f"open {unit}.cpp {name}"
            if end < hi:
                hints.setdefault(end, "")


def spans(pe, gaps, hints):
    """Split gaps at evidence addresses without extending evidence into adjacent gaps."""
    points = sorted(hints)
    for start, end in gaps:
        cuts = points[bisect_right(points, start):bisect_left(points, end)]
        for stop in [*cuts, end]:
            label = hints.get(start, "")
            if not label and pe.read(start, stop - start, code=True) == b"\xcc" * (stop - start):
                label = "CC bytes"
            yield start, stop, label
            start = stop


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--live", action="store_true")
    parser.add_argument("--jobs", type=int, default=2)
    parser.add_argument("--review", type=Path)
    args = parser.parse_args()
    entries = check_matches.submissions(args.live)
    objects = {}
    errors = check_matches.verify(entries, args.jobs, objects=objects)
    passed = {va: row for va, row in entries.items() if va not in errors}
    groups, statuses = proofs(passed, objects)
    pe, infos = verify_eh.image()
    covered, gaps = partition(pe, groups)
    hints = evidence(pe, infos, args.review)
    image_hints(gaps, hints, image_ranges.reviewed())
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow(("start", "end", "bytes", "evidence_at_start"))
    remaining = Counter()
    for start, stop, label in spans(pe, gaps, hints):
        kind = "CC" if label == "CC bytes" else "image" if label.startswith("open ") else "other"
        remaining[kind] += stop - start
        writer.writerow((hex(start), hex(stop), stop - start, label))
    print(f"{len(passed)}/{len(entries)} accepted, {statuses['exact']} exact EH pairs, "
          f"{sum(covered.values())} verified bytes {dict(covered)}, "
          f"{sum(remaining.values())} open bytes {dict(remaining)}", file=sys.stderr)
    for va, error in sorted(errors.items()):
        print(f"{va:#x} {error}", file=sys.stderr)
    return int(bool(errors or statuses["parent_failed"]))


if __name__ == "__main__":
    sys.exit(main())
