"""Loopback-only matching dashboard. Run python scripts/progress_server.py."""

import argparse
from collections import defaultdict
import csv
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import subprocess
import threading
import time
import traceback

from check_matches import BUILD, MANIFEST, ROOT, UnitCache, atomic_write, ledgers, number, submissions, verify
import verify_eh

QUEUE = BUILD / "queue/functions.csv"
PAGE = Path(__file__).with_name("progress") / "index.html"
HISTORY = BUILD / "progress.jsonl"
LAST = BUILD / "progress-last.json"


def catalog():
    with QUEUE.open() as stream:
        rows = {number(row["entry"]): dict(va=row["entry"], name=row["name_hint"],
                    size=int(row["size"]), leaf=row["status"] == "leaf",
                    unit=Path(row["source"]).stem, status="open")
                for row in csv.DictReader(stream)}
    # These two old entries were padding and a factory missing its first push.
    rows.pop(0x437558, None)
    rows.pop(0x437561, None)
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
    elif symbol.startswith("??"):
        name = {"4": "operator=", "8": "operator==", "9": "operator!="}.get(name[:1], name)
    return owner + "::" + name if owner else name


def byte_counts(functions):
    """Count each byte in known code intervals once, preferring proven ranges."""
    events = defaultdict(lambda: defaultdict(int))
    for row in functions:
        start = number(row["va"])
        events[start][row["status"]] += 1
        events[start + row["size"]][row["status"]] -= 1
    counts = dict.fromkeys(("matched", "failed", "pending", "open"), 0)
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


def snapshot(entries, errors, checked, history, eh=None):
    rows = catalog()
    proposals = {}
    verified = entries.keys() - errors.keys() if checked else set()
    teams = team_progress(verified, proposals)
    for va, item in (proposals | entries).items():
        if va in (0x437558, 0x437561):
            continue
        row = rows.setdefault(va, dict(va=f"0x{va:08x}", name="", leaf=False))
        row["unit"] = Path(item["source"]).stem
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
    return dict(updated=int(time.time()), verified_at=checked, head=log[0]["hash"],
                total=len(rows), bytes=sum(coverage.values()), byte_counts=coverage, eh=eh,
                matched=len(verified), matched_bytes=matched_bytes,
                leaves=sum(row["leaf"] for row in functions),
                leaf_matches=sum(rows[va]["leaf"] for va in verified),
                pending=sum(row["status"] == "pending" for row in functions),
                failed=sum(row["status"] == "failed" for row in functions),
                teams=teams, commits=log, functions=functions,
                history=history[-100:])


def revision(entries):
    paths = [ROOT / row["source"] for row in entries.values()]
    paths.extend((ROOT / "include").rglob("*.h"))
    paths.extend(ledgers())
    paths.append(ROOT / "orig/bulanci.exe")
    if MANIFEST.exists():
        paths.append(MANIFEST)
    return {p: p.stat().st_mtime_ns for p in set(paths)}


def refresh(server):
    history = [json.loads(line) for line in HISTORY.read_text().splitlines()] if HISTORY.exists() else []
    last = None
    checked, errors, eh = 0, {}, None
    cache = UnitCache()
    while True:
        try:
            entries = submissions(True)
            current = revision(entries)
            if current != last:
                server.busy = True
                objects = {}
                errors = verify(entries, jobs=3, cache=cache, objects=objects)
                passed = {va: row for va, row in entries.items() if va not in errors}
                report = verify_eh.verify_all(passed, objects)
                summary = report["summary"]
                eh = dict(mapped=summary["structurally_mapped"], exact=summary["statuses"].get("exact", 0),
                          code_bytes=report["code_bytes"], data_bytes=report["data_bytes"])
                checked = int(time.time())
                last = current
            data = snapshot(entries, errors, checked, history, eh)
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
