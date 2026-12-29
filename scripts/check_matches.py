"""Recompile complete translation units and verify the submitted code ranges."""

import argparse
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from functools import lru_cache
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import tempfile
import time

import match_leaf as leaf
import library_build

ROOT = leaf.ROOT
BUILD = ROOT / "build"
MANIFEST = ROOT / "config/bulanci/matches.jsonl"
FORBIDDEN = re.compile(
    r"\b(?:_+asm|asm|_+emit|volatile|STUB_BODY|_ReadWriteBarrier|param_\d+|"
    r"\wVar\d+|undefined\d*|(?:CONCAT|SUB|ZEXT)\d+)\b|"
    r"#\s*pragma\s+(?:optimize|intrinsic|function)\b|__declspec\s*\(\s*naked\b")


def number(value):
    return int(value, 0) if isinstance(value, str) else value


def ledgers():
    return [p for p in BUILD.glob("*.matches") if p.stem.isalnum()]


def submissions(live=False):
    paths = [MANIFEST]
    libraries = library_build.sources()
    if live:
        paths += sorted(ledgers(), key=lambda p: p.stat().st_mtime_ns)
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
            if source not in libraries and not re.fullmatch(r"src/bulanci/\w+\.cpp", source):
                raise ValueError(f"invalid source {source}")
            entries[addr] = dict(va=f"0x{addr:08x}", source=source, symbol=row["symbol"],
                                 size=number(row["size"]), bindings={
                                     k: number(v) for k, v in row["bindings"].items()})
            definition = row.get("definition", "")
            if re.fullmatch(r"include/bulanci/\w+\.h", definition):
                entries[addr]["definition"] = definition
    return dict(sorted(entries.items()))


@lru_cache(maxsize=256)
def source_markers(path, mtime):
    content = path.read_text(errors="replace")
    bodies = defaultdict(list)
    for kind, address, body in re.findall(
            r"//\s*!(FUNC|DECL)\s+(0x[\da-f]+)\s+BEGIN(.*?)//\s*!\1\s+\2\s+END",
            content, flags=re.I | re.S):
        body = re.sub(r"/\*.*?\*/|//[^\n]*", "", body, flags=re.S)
        if kind == "FUNC" or "{" in body:
            bodies[int(address, 16)].append(body)
    return dict(bodies)


def markers(path):
    return source_markers(path, path.stat().st_mtime_ns) if path.is_file() else {}


def review_body(source, va, size, body):
    """Only the independently reviewed image loops may use inline x86."""
    allowed = False
    for bad in FORBIDDEN.finditer(body):
        if bad.group() == "__asm":
            if allowed:
                continue
            import image_ranges
            target = image_ranges.reviewed().get(va)
            if (target and not target[2].startswith("Unwind ") and
                    source == f"src/bulanci/{target[1]}.cpp" and va + size == target[0]):
                allowed = True
                continue
        raise ValueError("source review required for " + bad.group())


def stamp(paths):
    return {path: path.stat().st_mtime_ns if path.is_file() else None for path in paths}


def include_path(name):
    # VC8 lowercases some include roots, even within a single invocation.
    name = name.replace("\\", "/")
    if os.name != "nt" and name[:2].lower() == "z:":
        name = name[2:]
    root = (ROOT / "include").as_posix() + "/"
    if name.lower().startswith(root.lower()):
        return ROOT / "include" / name[len(root):]
    return None


class UnitCache:
    """Keep live results only while all inputs from VC8 /showIncludes are unchanged."""

    def __init__(self):
        self.results = {}

    def check(self, item, objects=None):
        source, rows = item
        if source in self.results:
            saved_rows, inputs, errors, obj = self.results[source]
            if saved_rows == rows and stamp(inputs) == inputs:
                if objects is not None:
                    objects[source] = obj
                return errors
        return check_unit(item, self.results, objects)


def check_unit(item, cache=None, objects=None):
    source, rows = item
    src = ROOT / source
    log = BUILD / "verify" / (src.stem + ".log")
    try:
        library = src.suffix == ".c" and source in library_build.sources()
        if not library and not re.fullmatch(r"src/bulanci/\w+\.cpp", source):
            raise ValueError(f"invalid source {source}")
        started = time.time_ns()
        paths = {src} | library_build.inputs(source)
        with tempfile.TemporaryFile() as stream:
            try:
                obj = leaf.compile_unit(src, log=stream, dependencies=True)
            finally:
                stream.seek(0)
                messages = stream.read().decode("latin1").splitlines()
                diagnostics = []
                for message in messages:
                    if message.startswith("Note: including file:"):
                        path = include_path(message.partition("file:")[2].strip())
                        if path is not None:
                            paths.add(path)
                    else:
                        diagnostics.append(message)
                atomic_write(log, "\n".join(diagnostics) + "\n")
        if any(re.search(r"\bwarning [CD]\d{4}:", line) for line in diagnostics):
            return dict.fromkeys(rows, f"compiler warning, see {log.name}")
        bodies = {} if library else markers(src)
        header = ROOT / "include/bulanci" / (src.stem + ".h")
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        return {va: f"compile failed, see {log.name}" if isinstance(error, subprocess.CalledProcessError)
                else str(error) for va in rows}
    errors = {}
    for va, row in rows.items():
        try:
            # Vendor originals stay byte-for-byte intact. Their source identity
            # is pinned by checksums, and each target still needs its full COMDAT.
            if not library:
                candidates = bodies.get(va, [])
                if not candidates:
                    defining = ROOT / row["definition"] if "definition" in row else header
                    paths.add(defining)
                    candidates = markers(defining).get(va, [])
                if len(candidates) != 1:
                    raise ValueError("missing or duplicate function marker")
                review_body(source, va, row["size"], candidates[0])
            expected = leaf.original(va, row["size"])
            _, code = leaf.function(obj, va, row["symbol"], row["bindings"])
            if code != expected:
                offset = next((i for i, pair in enumerate(zip(code, expected))
                               if pair[0] != pair[1]), min(len(code), len(expected)))
                raise ValueError(f"difference +{offset:#x}, {len(code)} vs {len(expected)} bytes")
        except (ValueError, KeyError, struct.error) as error:
            errors[va] = str(error)[:160]
    inputs = stamp(paths)
    if any(t is not None and t > started for t in inputs.values()):
        return dict.fromkeys(rows, "source changed during build")
    if cache is not None and len(paths) > 1 and all(inputs.values()):
        cache[source] = rows, inputs, errors, obj
    if objects is not None:
        objects[source] = obj
    return errors


def verify(entries, jobs=4, cache=None, objects=None):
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
    collisions = {name: vas for name, vas in symbols.items() if len(vas) > 1}
    inspect = {entries[va]["source"] for vas in collisions.values() for va in vas}
    compiled = objects if objects is not None else {}
    leaf.reference_image.cache_clear()
    leaf.reference_image()
    def check(item):
        retain = compiled if objects is not None or item[0] in inspect else None
        if cache is not None:
            return cache.check(item, retain)
        return check_unit(item, objects=retain)

    with ThreadPoolExecutor(jobs) as pool:
        for failures in pool.map(check, units.items()):
            errors.update(failures)
    private = {source: leaf.private_functions(compiled[source]) for source in inspect if source in compiled}
    for symbol, vas in collisions.items():
        # Two C units can each have an unrelated static function of the same name.
        scopes = defaultdict(list)
        for va in vas:
            source = entries[va]["source"]
            if source in private:
                scopes[source if symbol in private[source] else None].append(va)
        for aliases in scopes.values():
            if len(aliases) > 1:
                errors.update(dict.fromkeys(aliases, "duplicate symbol"))
    return errors


def atomic_write(path, data):
    tmp = path.with_suffix(f".{os.getpid()}.tmp")
    tmp.write_text(data)
    tmp.replace(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--live", action="store_true", help="include build/*.matches")
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--record", action="store_true", help="write a replayable manifest of exact matches")
    args = parser.parse_args()
    entries = submissions(args.live)
    if not entries:
        parser.error("empty manifest")
    errors = verify(entries, args.jobs)
    for addr, reason in sorted(errors.items()):
        print(f"{addr:#010x} {entries[addr]['source']} {reason}")
    passed = {va: row for va, row in entries.items() if va not in errors}
    if args.record:
        if not args.live:
            parser.error("--record requires --live")
        # A concurrent edit can temporarily break a unit. Never silently
        # drop a previously checked entry from the committed baseline.
        durable = submissions()
        durable.update(passed)
        atomic_write(MANIFEST, "".join(json.dumps(row, separators=(",", ":")) + "\n"
                                       for va, row in sorted(durable.items())))
    print(f"{len(passed)}/{len(entries)} exact, {sum(r['size'] for r in passed.values())} bytes")
    report = dict(time=int(time.time()), entries=entries, errors=errors)
    atomic_write(BUILD / "verified.json", json.dumps(report))
    return int(bool(errors))


if __name__ == "__main__":
    raise SystemExit(main())
