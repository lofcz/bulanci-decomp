# /// script
# requires-python = ">=3.10"
# dependencies = ["capstone==5.0.6", "pefile==2024.8.26", "networkx==3.4.2"]
# ///
"""Audit Ghidra ranges against the original PE and schedule by direct dependencies."""
import argparse
import csv
import hashlib
import json
import re
from collections import Counter, defaultdict
from pathlib import Path

import capstone as cs
import networkx as nx
import pefile

ROOT = Path(__file__).resolve().parents[1]
CONFIG = ROOT / "config/bulanci"
MARKER = re.compile(r"// !FUNC (0x[\da-fA-F]+) BEGIN(.*?)// !FUNC \1 END", re.S)


def sources():
    result = defaultdict(list)
    for path in sorted((ROOT / "src/bulanci").glob("*.cpp")):
        for match in MARKER.finditer(path.read_text(errors="replace")):
            result[int(match[1], 16)].append((path.name, "STUB_BODY" in match[2]))
    return result


def audit(fn, base, data, decoder):
    """Keep both sources of edges. Reject optimistic leaf classifications."""
    va = fn["entry"]
    issues, deps, starts, targets = set(), set(), set(), set()
    listing = []
    ranges = fn["ranges"]
    if fn.get("split_instruction"):
        issues.add("split-instruction")
    if len(ranges) != 1 or ranges[0][0] != va:
        issues.add("split")

    def edge(kind, dest):
        if dest is None:
            issues.add("unresolved")
        elif kind == "call" or not any(a <= dest <= b for a, b in ranges):
            deps.add(dest)
        else:
            targets.add(dest)

    coverage = set()
    for block in fn["blocks"]:
        lo, hi = block["start"], block["end"]
        if not base <= lo <= hi < base + len(data):
            issues.add("outside-text")
            continue
        if not any(a <= lo <= hi <= b for a,b in ranges):
            issues.add("block-outside-body")
        if not coverage.isdisjoint(range(lo, hi + 1)):
            issues.add("overlap")
        coverage.update(range(lo, hi + 1))
        flows = set()
        for e in block["edges"]:
            if e["kind"] == "return":
                continue
            if e["computed"]:
                issues.add("indirect")
            flows.add((e["site"], e["kind"], e["target"]))
            edge(e["kind"], e["target"])
        pos = lo
        last = None
        for ins in decoder.disasm(data[lo-base:hi-base+1], lo):
            starts.add(ins.address)
            pos += ins.size
            last = ins.mnemonic
            listing.append(f"{ins.address:08x}  {ins.bytes.hex():20} {last} {ins.op_str}".rstrip())
            if ins.group(cs.CS_GRP_CALL) or ins.group(cs.CS_GRP_JUMP):
                kind = "call" if ins.group(cs.CS_GRP_CALL) else "jump"
                if len(ins.operands) != 1 or ins.operands[0].type != cs.CS_OP_IMM:
                    issues.add("indirect")
                else:
                    dest = ins.operands[0].imm & 0xffffffff
                    edge(kind, dest)
                    if (ins.address, kind, dest) not in flows:
                        issues.add("flow-disagreement")
            elif ins.group(cs.CS_GRP_INT) or last in ("ud2", "hlt"):
                issues.add("trap")
            if pos <= hi and (ins.group(cs.CS_GRP_RET) or last == "jmp"):
                issues.add("past-terminator")
        if pos != hi + 1:
            issues.add("decode")
        if last not in ("jmp", "ret", "retf"):
            if not any(a <= pos <= b for a, b in ranges):
                issues.add("open-end")
            else:
                targets.add(pos)
    if len(coverage) != sum(b-a+1 for a, b in ranges) or va not in starts:
        issues.add("coverage")
    if targets - starts:
        issues.add("mid-instruction")
    return deps, issues, listing, coverage


def layers(graph):
    # Collapse recursion before ranking. Each component follows every known callee.
    dag = nx.condensation(graph)
    ranks = {}
    for node in reversed(list(nx.topological_sort(dag))):
        ranks[node] = max((ranks[c] + 1 for c in dag[node]), default=0)
    return {va: (ranks[n], min(dag.nodes[n]["members"]))
            for va, n in dag.graph["mapping"].items()}


def addr(va):
    return f"0x{va:08x}"


def addresses(values):
    return " ".join(map(addr, sorted(values)))


def write_table(path, rows):
    with path.open("w", newline="", encoding="utf-8") as out:
        writer = csv.DictWriter(out, fieldnames=rows[0].keys(), lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def distribute(rows, workers):
    # Longest first avoids assigning all expensive routines to a single worker.
    loads = [0] * workers
    for row in sorted(rows, key=lambda r: (-r["size"], r["entry"])):
        if row["status"] == "leaf":
            worker = loads.index(min(loads))
            row["worker"] = worker + 1
            loads[worker] += row["size"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blocks", type=Path, default=ROOT / "build/blocks.jsonl")
    parser.add_argument("--out", type=Path, default=ROOT / "build/queue")
    parser.add_argument("--workers", type=int, default=32)
    args = parser.parse_args()
    if args.workers < 1:
        parser.error("workers must be positive")
    raw = (ROOT / "orig/bulanci.exe").read_bytes()
    if hashlib.sha1(raw).hexdigest() != "cab343aabc006a7ac8aef60901becb8bfd70d875":
        parser.error("unexpected reference executable")
    pe = pefile.PE(data=raw, fast_load=True)
    section = next(s for s in pe.sections if s.Name.rstrip(b"\0") == b".text")
    base = pe.OPTIONAL_HEADER.ImageBase + section.VirtualAddress
    data = section.get_data()[:section.Misc_VirtualSize]
    decoder = cs.Cs(cs.CS_ARCH_X86, cs.CS_MODE_32)
    decoder.detail = True
    with (CONFIG / "mapping.csv").open(encoding="utf-8-sig") as src:
        old = {int(row[2], 16): int(row[3], 16) for row in csv.reader(src, delimiter=";") if row}
    with (CONFIG / "eh_funclet_parents.csv").open() as src:
        eh = {int(row["funclet_addr"], 16) for row in csv.DictReader(src)}
    files = sources()
    functions = {}
    for line in args.blocks.read_text().splitlines():
        fn = json.loads(line)
        if fn["entry"] in functions:
            parser.error("duplicate entry")
        functions[fn["entry"]] = fn
    if not functions:
        parser.error("empty block export")
    graph = nx.DiGraph()
    graph.add_nodes_from(functions)
    owner, flags, listings, edges = {}, {}, {}, {}
    for va, fn in functions.items():
        deps, issues, listing, covered = audit(fn, base, data, decoder)
        for p in covered:
            other = owner.setdefault(p, va)
            if other != va:
                issues.add("shared")
                flags[other].add("shared")
        if deps - functions.keys():
            issues.add("unknown-target")
        graph.add_edges_from((va, d) for d in deps if d in functions)
        if va in eh or re.search(r"(^|::)(unwind|catch[_@]|eh_|atexit_|_?ehhandler)", fn["name"], re.I):
            issues.add("helper")
        if fn["thunk"]:
            issues.add("thunk")
        size = sum(b-a+1 for a,b in fn["ranges"])
        if old.get(va) != size:
            issues.add("size-change" if va in old else "unmapped")
        if len(files[va]) != 1:
            issues.add("duplicate-source" if files[va] else "no-source")
        flags[va], listings[va], edges[va] = issues, listing, deps
    ranks = layers(graph)
    rows = []
    args.out.mkdir(parents=True, exist_ok=True)
    for va, fn in functions.items():
        rank, group = ranks[va]
        source = files[va]
        if flags[va]:
            status = "review"
        elif edges[va]:
            status = "dependent"
        elif source[0][1]:
            status = "leaf"
        else:
            status = "recheck"
        rows.append(dict(entry=addr(va), status=status, wave=rank, component=addr(group),
                         size=sum(b-a+1 for a,b in fn["ranges"]), blocks=len(fn["blocks"]),
                         callers=graph.in_degree(va), callees=addresses(edges[va]),
                         flags=" ".join(sorted(flags[va])), source=" ".join(p for p,_ in source),
                         name_hint=fn["name"], worker=""))
    distribute(rows, args.workers)
    write_table(args.out / "functions.csv", rows)
    with (args.out / "packets.jsonl").open("w") as out:
        for row in rows:
            va = int(row["entry"], 16)
            print(json.dumps(dict(**row, incoming=addresses(graph.predecessors(va)),
                                  asm=listings[va], ghidra=functions[va])), file=out)
    missing = old.keys() - functions.keys()
    (args.out / "missing.txt").write_text("".join(addr(v)+"\n" for v in sorted(missing)))
    with (args.out / "gaps.txt").open("w") as out:
        mask = bytes(base+i not in owner for i in range(len(data)))
        for gap in re.finditer(rb"\x01+", mask):
            start, end = gap.span()
            body = data[start:end].strip(b"\xcc")
            if body:
                print(addr(base+data.index(body, start, end)), len(body), file=out)
    print(len(rows), "functions,", sum(r["blocks"] for r in rows), "blocks,", len(missing), "missing from DB")
    print(Counter(r["status"] for r in rows))
    print(Counter(f for ff in flags.values() for f in ff))


if __name__ == "__main__":
    main()
