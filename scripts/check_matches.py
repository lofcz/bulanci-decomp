"""Recompile complete translation units and verify the submitted code ranges."""

import argparse
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import time

import match_leaf as leaf

ROOT = leaf.ROOT
BUILD = ROOT / "build"
MANIFEST = ROOT / "config/bulanci/matches.jsonl"
FORBIDDEN = re.compile(
    r"\b(?:_+asm|asm|_emit|volatile|STUB_BODY|_ReadWriteBarrier|param_\d+|"
    r"\wVar\d+|undefined\d*|(?:CONCAT|SUB|ZEXT)\d+)\b|"
    r"#\s*pragma\s+(?:optimize|intrinsic|function)\b|__declspec\s*\(\s*naked\b")


def number(value):
    return int(value, 0) if isinstance(value, str) else value


def submissions(live=False):
    paths = [MANIFEST]
    if live:
        paths += sorted(BUILD.glob("*.matches"), key=lambda p: p.stat().st_mtime_ns)
    entries = {}
    for path in paths:
        if not path.exists():
            continue
        claimed = set()
        for line in path.read_text().splitlines():
            if not line.strip():
                continue
            row = json.loads(line)
            addr = number(row["va"])
            if addr in claimed:
                raise ValueError(f"{path} duplicates {addr:#x}")
            claimed.add(addr)
            source = row["source"]
            if not re.fullmatch(r"src/bulanci/\w+\.cpp", source):
                raise ValueError(f"invalid source {source}")
            entries[addr] = dict(va=f"0x{addr:08x}", source=source, symbol=row["symbol"],
                                 size=number(row["size"]), bindings={
                                     k: number(v) for k, v in row["bindings"].items()})
    return dict(sorted(entries.items()))


def check_unit(item):
    source, rows = item
    src = ROOT / source
    log = BUILD / "verify" / (src.stem + ".log")
    try:
        content = src.read_text(errors="replace")
        with log.open("wb") as stream:
            obj = leaf.compile_unit(src, log=stream)
        if content != src.read_text(errors="replace"):
            raise ValueError("source changed during build")
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        return {va: f"compile failed, see {log.name}" if isinstance(error, subprocess.CalledProcessError)
                else str(error) for va in rows}
    errors = {}
    for va, row in rows.items():
        try:
            marker = rf"// !FUNC 0x0*{va:x} "
            bodies = re.findall(marker + r"BEGIN(.*?)" + marker + r"END", content, re.I | re.S)
            if len(bodies) != 1:
                raise ValueError("missing or duplicate function marker")
            body = re.sub(r"/\*.*?\*/|//[^\n]*", "", bodies[0], flags=re.S)
            bad = FORBIDDEN.search(body)
            if bad:
                raise ValueError("source review required for " + bad.group())
            expected = leaf.original(va, row["size"])
            _, code = leaf.function(obj, va, row["symbol"], row["bindings"])
            if code != expected:
                offset = next((i for i, pair in enumerate(zip(code, expected))
                               if pair[0] != pair[1]), min(len(code), len(expected)))
                raise ValueError(f"difference +{offset:#x}, {len(code)} vs {len(expected)} bytes")
        except (ValueError, KeyError, struct.error) as error:
            errors[va] = str(error)[:160]
    return errors


def verify(entries, jobs=4):
    (BUILD / "verify").mkdir(parents=True, exist_ok=True)
    units = defaultdict(dict)
    symbols = defaultdict(list)
    errors = {}
    last_end = 0
    for va, row in sorted(entries.items()):
        units[row["source"]][va] = row
        symbols[row["symbol"]].append(va)
        if va < last_end:
            errors[va] = "overlapping submission"
        last_end = max(last_end, va + row["size"])
    for aliases in symbols.values():
        if len(aliases) > 1:
            errors.update(dict.fromkeys(aliases, "duplicate symbol"))
    leaf.reference_image.cache_clear()
    leaf.reference_image()
    with ThreadPoolExecutor(jobs) as pool:
        for failures in pool.map(check_unit, units.items()):
            errors.update(failures)
    return errors


def atomic_write(path, data):
    tmp = path.with_suffix(f".{os.getpid()}.tmp")
    tmp.write_text(data)
    tmp.replace(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--live", action="store_true", help="include build/*.matches")
    parser.add_argument("--jobs", type=int, default=4)
    args = parser.parse_args()
    entries = submissions(args.live)
    if not entries:
        parser.error("empty manifest")
    errors = verify(entries, args.jobs)
    for addr, reason in sorted(errors.items()):
        print(f"{addr:#010x} {entries[addr]['source']} {reason}")
    passed = {va: row for va, row in entries.items() if va not in errors}
    print(f"{len(passed)}/{len(entries)} exact, {sum(r['size'] for r in passed.values())} bytes")
    report = dict(time=int(time.time()), entries=entries, errors=errors)
    atomic_write(BUILD / "verified.json", json.dumps(report))
    return int(bool(errors))


if __name__ == "__main__":
    raise SystemExit(main())
