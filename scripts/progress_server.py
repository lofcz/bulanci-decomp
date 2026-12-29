"""Loopback-only matching dashboard. Run python scripts/progress_server.py."""

import argparse
from bisect import bisect_right
from collections import defaultdict
import csv
from functools import lru_cache
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import re
import subprocess
import threading
import time
import traceback

from check_matches import BUILD, MANIFEST, ROOT, UnitCache, atomic_write, ledgers, number, submissions, verify
from eh.coff import parse
import build_game
import check_image_handlers
import check_startup
import image_ranges
import library_build
import verify_codec_data
import verify_crt
import verify_eh
import verify_engine_data
import verify_rtti
import verify_sdk

QUEUE = BUILD / "queue/functions.csv"
PAGE = Path(__file__).with_name("progress") / "index.html"
HISTORY = BUILD / "progress.jsonl"
LAST = BUILD / "progress-last.json"


@lru_cache(maxsize=1)
def _digest(path, inode, modified, changed, size):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def saved_build(path):
    """Report the saved executable independently of current source coverage."""
    try:
        info = path.stat()
        digest = _digest(path, info.st_ino, info.st_mtime_ns, info.st_ctime_ns, info.st_size)
    except FileNotFoundError:
        return None
    return dict(sha256=digest, bytes=info.st_size, built_at=int(info.st_mtime),
                exact=digest == build_game.RELEASE_SHA256)


@lru_cache(maxsize=1)
def split_ranges(path, mtime):
    """Keep the original noncontiguous ranges from this queue's block export."""
    ranges = {}
    with path.open() as stream:
        for packet in map(json.loads, stream):
            if "split" in packet["flags"].split():
                ranges[number(packet["entry"])] = [
                    (start, last + 1) for start, last in packet["ghidra"]["ranges"]]
    return ranges


def catalog():
    with QUEUE.open() as stream:
        rows = {number(row["entry"]): dict(va=row["entry"], name=row["name_hint"],
                    size=int(row["size"]), leaf=row["status"] == "leaf",
                    unit=Path(row["source"]).stem, status="open")
                for row in csv.DictReader(stream)}
    packets = QUEUE.with_name("packets.jsonl")
    if packets.exists():
        for va, ranges in split_ranges(packets, packets.stat().st_mtime_ns).items():
            if va in rows and sum(end - start for start, end in ranges) == rows[va]["size"]:
                rows[va]["ranges"] = ranges
    # These two old entries were padding and a factory missing its first push.
    rows.pop(0x437558, None)
    rows.pop(0x437561, None)
    # Include the packed writers missed by the export. An inline catch
    # belongs to its parent, and cleanup labels belong to one EH section.
    starts = sorted(rows)
    for va, (end, unit, name) in image_ranges.reviewed().items():
        for other in starts[bisect_right(starts, va):bisect_right(starts, end - 1)]:
            if all(va <= a < b <= end for a, b in intervals(rows[other])):
                del rows[other]
        handler = name.startswith("Unwind ")
        rows[va] = dict(va=f"0x{va:08x}", name=name, size=end - va, unit=unit,
                        leaf=rows.get(va, {}).get("leaf", unit == "CDSImage"),
                        status="open", reason="Associated exception code" if handler else
                        "C++ implementation of a routine containing handwritten assembly")
    return rows


def team_progress(verified, proposals):
    teams = []
    local = {}
    for path in ledgers():
        local[path.stem] = {number(row["va"]) for row in
                            (json.loads(s) for s in path.read_text().splitlines() if s.strip())}
    primary = set().union(*(vas for owner, vas in local.items()
                            if not owner.startswith("g") or not owner[1:].isdigit()))
    if primary:
        teams.append(dict(id="Core", assigned=len(primary), submitted=len(primary),
                          verified=len(primary & verified),
                          updated=int(max(p.stat().st_mtime for p in ledgers() if not p.stem.startswith("g")))))
    for folder in sorted((BUILD / "teams").glob("g[0-9][0-9]")):
        assigned = set()
        for path in folder.glob("*.tsv"):
            for line in path.read_text().splitlines():
                fields = line.split("\t")
                if len(fields) >= 5 and fields[0].isdigit() and fields[1].startswith("0x"):
                    assigned.add(number(fields[1]))
        if not assigned:
            continue
        files = list(folder.glob("*/match.json"))
        submitted = set(local.get(folder.name, set()))
        for path in files:
            try:
                row = json.loads(path.read_text())
                va = number(row["va"])
                submitted.add(va)
                proposals[va] = row
            except (OSError, KeyError, ValueError):
                continue
        assigned.update(submitted)
        teams.append(dict(id=folder.name, assigned=len(assigned),
                          submitted=len(submitted), verified=len(submitted & verified),
                          updated=int(max((p.stat().st_mtime for p in files + [BUILD / (folder.name + ".matches")]
                                           if p.exists()), default=folder.stat().st_mtime))))
    return teams


def commits():
    output = subprocess.check_output(
        ["git", "log", "-12", "--format=%h%x09%ct%x09%s"], cwd=ROOT, timeout=5)
    return [dict(hash=h, time=int(t), subject=s) for h, t, s in
            (line.split("\t", 2) for line in output.decode(errors="replace").splitlines())]


def display_name(symbol):
    if symbol.startswith("__unwindfunclet$"):
        parent, _, index = symbol[len("__unwindfunclet$"):].rpartition("$")
        return f"Unwind {display_name(parent)} [{index}]"
    if symbol.startswith("__ehhandler$"):
        return "Exception handler for " + display_name(symbol[len("__ehhandler$"):])
    if symbol.startswith(("??2@", "??3@")):
        return "operator new" if symbol[2] == "2" else "operator delete"
    instance = re.match(r"\?\?([01])\?\$(\w+)@(?:[VU](\w+)@|\$0([A-P]+)@)", symbol)
    if instance:
        kind, cls, arg, number = instance.groups()
        if number:
            arg = int(number.translate(str.maketrans("ABCDEFGHIJKLMNOP", "0123456789ABCDEF")), 16)
        return f"{cls}<{arg}>::{'~' if kind == '1' else ''}{cls}"
    if symbol.startswith(("??__E", "??__F")):
        action = "Initialize" if symbol[4] == "E" else "Destroy"
        name = symbol[5:]
        if name.startswith("?"):
            return action + " " + display_name(name)
        return action + " " + name.split("@", 1)[0]
    if symbol.startswith("??$"):
        pixel = re.match(r"\?\?\$(\w+)@\$0(\d)@PixelOps@@", symbol)
        if pixel:
            return f"PixelOps::{pixel[1]}<{int(pixel[2]) + 1}>"
        cast = re.match(r"\?\?\$CastClassInterface@V(\w+)@@V(\w+)@@", symbol)
        if cast:
            return f"CastClassInterface<{cast[1]}, {cast[2]}>"
        method = re.match(r"\?\?\$(\w+)@.*?@(\w+)@@S", symbol)
        if method:
            return f"{method[2]}::{method[1]}"
        return symbol
    parts = symbol.lstrip("?").split("@")
    if len(parts) < 2:
        return symbol.lstrip("_")
    name, owner = parts[:2]
    if symbol.startswith("??0"):
        owner = name[1:]
        name = owner
    elif symbol.startswith("??1"):
        owner = name[1:]
        name = "~" + owner
    elif symbol.startswith(("??_G", "??_E")):
        owner = name[2:]
        name = "deleting destructor"
    elif symbol.startswith(("??4", "??8", "??9")):
        owner, name = name[1:], {"4": "operator=", "8": "operator==", "9": "operator!="}[name[0]]
    elif owner.startswith("?$"):
        owner = owner[2:]
    return owner + "::" + name if owner else name


def intervals(row):
    if "ranges" in row:
        return row["ranges"]
    start = number(row["va"])
    return [(start, start + row["size"])]


def byte_counts(functions):
    """Count each byte in known code intervals once, preferring proven ranges."""
    events = defaultdict(lambda: defaultdict(int))
    for row in functions:
        for start, end in intervals(row):
            events[start][row["status"]] += 1
            events[end][row["status"]] -= 1
    counts = dict.fromkeys(("matched", "failed", "pending", "covered", "open"), 0)
    active = counts.copy()
    previous = 0
    for position, changes in sorted(events.items()):
        for key in counts:
            if active[key]:
                counts[key] += position - previous
                break
        for key, delta in changes.items():
            active[key] += delta
        previous = position
    return counts


def source_counts(passed):
    """Keep archived CRT code and data out of recompiled function counts."""
    counts = defaultdict(lambda: {"functions": 0, "bytes": 0})
    for row in passed.values():
        src = Path(row["source"])
        key = src.parent.name if src.parts[0] == "third_party" else "Game and engine"
        counts[key]["functions"] += 1
        counts[key]["bytes"] += row["size"]
    return dict(sorted(counts.items()))


def executable_coverage(sections, intervals):
    """Measure verified file-backed bytes, including data stored in executable sections."""
    ranges = [(lo, hi) for lo, hi, _, flags in sections if flags & 0x20000000]
    total = sum(hi - lo for lo, hi in ranges)
    covered = 0
    for lo, hi in ranges:
        cursor = lo
        for start, end in sorted(intervals):
            if start >= hi:
                break
            covered += max(0, min(hi, end) - max(cursor, start))
            cursor = max(cursor, end)
    return dict(verified=covered, total=total)


def covered_ranges(rows, proofs, labels=None):
    """Only retire a queue range if a separate proof covers every byte."""
    spans = sorted(proofs)
    starts = [s[0] for s in spans]
    for row in rows.values():
        if row["status"] != "open" or row["size"] <= 0:
            continue
        ranges = intervals(row)
        i = bisect_right(starts, min(a for a, _ in ranges)) - 1
        if i < 0:
            continue
        start, end, owner = spans[i]
        if all(b <= end for _, b in ranges):
            row.update(status="covered", reason=owner)
            if labels and start in labels:
                unit, symbols = labels[start]
                row["unit"] = unit
                name = symbols.get(number(row["va"]) - start)
                if name:
                    row["name"] = display_name(name) if name.startswith(("?", "__unwind", "__ehhandler")) else name
                elif row["name"].startswith("_Globals::"):
                    row["name"] = row["name"].removeprefix("_Globals::")


def handler_labels(engine, objects, results):
    by_source = defaultdict(list)
    for va, result in results.items():
        if result["status"] == "exact":
            by_source[engine[va]["source"]].extend(s for s in result["sections"] if s["kind"] == ".text$x")
    labels = {}
    for source, sections in by_source.items():
        obj = parse(objects[source])
        for section in sections:
            code = obj.sections[section["section"]]
            labels[section["va"]] = (Path(source).stem, dict(code.function_symbols()))
    return labels


def extra_checks(passed, objects):
    engine = {va: r for va, r in passed.items() if r["source"].startswith("src/")}
    extra = {}
    reserved = [{"va": va, "size": row["size"]} for va, row in passed.items()]
    # A shared header can change between builds of two units. Never retain a
    # previous successful graph when the current snapshot has conflicting types.
    tables = {}
    proofs = []
    labels = {}
    kinds = {"eh": (".text$x", "VC8 exception handler"),
             "jpeg": (".text$x", "JPEG cleanup code only. Catch metadata is checked separately."),
             "crt": ("code", "VC8 runtime archive"), "sdk": ("thunk", "SDK import thunk")}
    for key in ("rtti", "eh", "jpeg", "crt", "sdk", "codec", "engine", "startup"):
        try:
            if key == "eh":
                report = verify_eh.verify_all(engine, objects, trusted=tables)
                labels.update(handler_labels(engine, objects, report["rows"]))
                summary = report["summary"]
                extra[key] = dict(mapped=summary["structurally_mapped"],
                                  exact=summary["statuses"].get("exact", 0),
                                  code_bytes=report["code_bytes"], data_bytes=report["data_bytes"])
            elif key == "rtti":
                report = verify_rtti.verify_all(engine, objects, reserved=reserved)
                summary = report["summary"]
                tables = report["table_bindings"]
                extra[key] = dict(mapped=summary["mapped"], exact=summary["statuses"].get("exact", 0),
                                  conflicts=summary["conflicts"], data_bytes=report["data_bytes"])
            elif key == "jpeg":
                sections = check_image_handlers.code_sections(passed, objects, reserved)
                report = dict(sections=sections)
                extra[key] = dict(code_bytes=sum(s["size"] for s in sections),
                                  cleanups=len(sections),
                                  different_catches=sum(s["catch_rebuilt"] != s["catch_retail"]
                                                        for s in sections))
            elif key == "crt":
                report = verify_crt.verify_all(reserved)
                for section in report["sections"]:
                    if section["kind"] == "code":
                        member = Path(section["member"].replace("\\", "/")).stem
                        labels[section["va"]] = ("CRT/" + member, dict(section["functions"]))
                extra[key] = dict(code_bytes=report["code_bytes"], data_bytes=report["data_bytes"],
                                  sections=report["summary"]["code_sections"])
            elif key == "sdk":
                report = verify_sdk.verify_all(reserved)
                extra[key] = dict(data_bytes=report["data_bytes"], thunk_bytes=report["thunk_bytes"],
                                  import_bytes=report["import_bytes"], imports=len(report["imports"]))
            elif key == "codec":
                report = verify_codec_data.verify_all(objects, reserved)
                extra[key] = dict(data_bytes=report["data_bytes"], **report["summary"])
            elif key == "startup":
                report = check_startup.verify_contributions(engine, objects, reserved)
                extra[key] = dict(data_bytes=report["data_bytes"], initializers=report["initializers"])
            else:
                report = verify_engine_data.verify_all(engine, objects, reserved)
                extra[key] = dict(data_bytes=report["data_bytes"], **report["summary"])
            if key in kinds:
                kind, label = kinds[key]
                proofs.extend((s["va"], s["va"] + s["size"], label)
                              for s in report["sections"] if s["kind"] == kind)
            reserved.extend(report["sections"])
        except (ValueError, KeyError, OSError) as exc:
            extra[key + "_error"] = str(exc)[:160]
            traceback.print_exc()
    reader, _ = verify_eh.image()
    extra["executable"] = executable_coverage(
        reader.sections, [(r["va"], r["va"] + r["size"]) for r in reserved])
    extra["proofs"] = proofs
    extra["labels"] = labels
    return extra


def hourly_changes(history, now, hours=6):
    """Net verified gains from the last reading before each hour boundary."""
    if not history:
        return []
    start = max(history[0]["time"], (now // 3600 - hours + 1) * 3600)
    index = 0
    result = []
    while start < now:
        while index + 1 < len(history) and history[index + 1]["time"] < start:
            index += 1
        before = history[index]
        boundary = (start // 3600 + 1) * 3600
        while index + 1 < len(history) and history[index + 1]["time"] < min(boundary, now + 1):
            index += 1
        after = history[index]
        result.append(dict(start=start, end=min(boundary, now),
                           matched=after["matched"] - before["matched"],
                           bytes=after["bytes"] - before["bytes"]))
        start = boundary
    return result[::-1]


def snapshot(entries, errors, checked, history, extra=None):
    extra = dict(extra or {})
    rows = catalog()
    covered_ranges(rows, extra.pop("proofs", ()), extra.pop("labels", None))
    proposals = {}
    verified = entries.keys() - errors.keys() if checked else set()
    sources = source_counts({va: entries[va] for va in verified})
    teams = team_progress(verified, proposals)
    for va, item in (proposals | entries).items():
        if va in (0x437558, 0x437561):
            continue
        # A previous worker's scratch proposal can predate identification
        # of its enclosing runtime or unwind section.
        if va not in entries and rows.get(va, {}).get("status") == "covered":
            continue
        row = rows.setdefault(va, dict(va=f"0x{va:08x}", name="", leaf=False))
        source = Path(item["source"])
        row["unit"] = source.stem
        if source.parts[0] == "third_party":
            row["unit"] = source.parent.name + "/" + source.stem
        # A submitted COMDAT replaces the old Ghidra ranges in their entirety.
        row.pop("ranges", None)
        row["size"] = number(item["size"])
        if va in entries:
            row["name"] = display_name(item["symbol"])
        row["status"] = "matched" if va in verified else "failed" if va in errors else "pending"
        if va in errors:
            row["reason"] = errors[va]
            if errors[va] == "source changed during build":
                row["status"] = "pending"
    # Some old Ghidra ranges treat an inline catch or switch tail as a
    # second function. A complete matching COMDAT owns these bytes once.
    end = 0
    for va in sorted(rows):
        if va < end and va not in entries:
            del rows[va]
        elif va in verified:
            end = va + rows[va]["size"]
    functions = [rows[va] for va in sorted(rows)]
    log = commits()
    coverage = byte_counts(functions)
    matched_bytes = coverage["matched"]
    point = dict(time=checked, matched=len(verified), bytes=matched_bytes)
    if checked and (not history or any(point[k] != history[-1][k] for k in ("matched", "bytes"))):
        history.append(point)
        with HISTORY.open("a") as stream:
            print(json.dumps(point), file=stream)
    now = int(time.time())
    return dict(updated=now, verified_at=checked, head=log[0]["hash"],
                total=len(rows), bytes=sum(coverage.values()), byte_counts=coverage, sources=sources,
                matched=len(verified), matched_bytes=matched_bytes,
                leaves=sum(row["leaf"] for row in functions),
                leaf_matches=sum(rows[va]["leaf"] for va in verified),
                pending=sum(row["status"] == "pending" for row in functions),
                failed=sum(row["status"] == "failed" for row in functions),
                teams=teams, commits=log, functions=functions,
                history=history[-100:], hourly=hourly_changes(history, now), **(extra or {}))


def revision(entries):
    paths = [ROOT / row["source"] for row in entries.values()]
    paths.extend(ROOT / name for name in verify_engine_data.sources())
    paths.extend((ROOT / "include").rglob("*.h"))
    paths.extend(ledgers())
    paths.extend((ROOT / "orig/bulanci.exe", verify_crt.MANIFEST, verify_crt.LIBRARY, QUEUE,
                  verify_codec_data.MANIFEST, verify_engine_data.MANIFEST, verify_sdk.IMPORTS,
                  ROOT / "config/bulanci/ghidra_functions_dump.csv", check_startup.ORDER))
    paths.extend(directory / name for name in verify_sdk.HASHES
                 for directory in (verify_sdk.SDK, verify_sdk.PLATFORM))
    paths.extend(p for p in library_build.VENDOR.rglob("*") if p.is_file())
    if MANIFEST.exists():
        paths.append(MANIFEST)
    return {p: p.stat().st_mtime_ns if p.exists() else None for p in set(paths)}


def refresh(server):
    history = [json.loads(line) for line in HISTORY.read_text().splitlines()] if HISTORY.exists() else []
    last = None
    checked, errors, extra = 0, {}, {}
    cache = UnitCache()
    while True:
        try:
            entries = submissions(True)
            current = revision(entries)
            if current != last:
                server.busy = True
                objects = {}
                errors = verify(entries, jobs=3, cache=cache, objects=objects)
                # Raster and codec units can contribute tables without matched code.
                # Compile them with the same cache and dependency checks.
                tables = verify_codec_data.sources() | verify_engine_data.sources()
                for source in sorted(tables - objects.keys()):
                    cache.check((source, {}), objects)
                passed = {va: row for va, row in entries.items() if va not in errors}
                extra = extra_checks(passed, objects)
                # A patch and its checksum can land on opposite sides of a
                # build. Recheck changed inputs before publishing failures.
                if (errors or any(key.endswith("_error") for key in extra)) and current != revision(entries):
                    last = None
                    continue
                checked = int(time.time())
                last = current
            data = snapshot(entries, errors, checked, history, extra)
            data["release"] = saved_build(build_game.EXACT_OUT / "bulanci.exe")
            content = json.dumps(data, separators=(",", ":"))
            if not server.progress or server.busy:
                atomic_write(LAST, content)
            server.progress = content.encode()
            server.failure = False
        except Exception:
            server.failure = True
            traceback.print_exc()
        finally:
            server.busy = False
        time.sleep(3)


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/":
            content, kind = PAGE.read_bytes(), "text/html"
        elif self.path == "/api/progress":
            content, kind = self.server.progress, "application/json"
            if not content:
                self.send_error(503, "Compiling")
                return
        else:
            self.send_error(404)
            return
        self.send_response(200)
        self.send_header("Content-Type", kind + "; charset=utf-8")
        self.send_header("Cache-Control", "no-store")
        status = "retry" if self.server.failure else "checking" if self.server.busy else "live"
        self.send_header("X-Verification", status)
        self.send_header("Content-Length", str(len(content)))
        self.end_headers()
        self.wfile.write(content)

    def log_request(self, *args):
        pass


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=8765)
    args = parser.parse_args()
    if not QUEUE.exists():
        parser.error("generate build/queue/functions.csv with leaf_queue.py first")
    with ThreadingHTTPServer(("127.0.0.1", args.port), Handler) as server:
        server.progress = LAST.read_bytes() if LAST.exists() else None
        server.busy = True
        server.failure = False
        threading.Thread(target=refresh, args=(server,), daemon=True).start()
        print(f"http://127.0.0.1:{server.server_port}/", flush=True)
        server.serve_forever()
