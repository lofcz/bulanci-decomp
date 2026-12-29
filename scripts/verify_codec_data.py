"""Verify complete initialized VC8 codec data sections from compiled objects.

The caller supplies objects keyed by repository-relative vendor source path.
Existing function bindings distinguish identical tables in different units.
Only unique relocation-free blocks can stand without a caller reference.
"""
import argparse
from collections import defaultdict
import json

import library_build
import match_leaf as leaf
from eh.coff import parse
from eh.funcinfo import PEReader
from verify_crt import address, require


MANIFEST = leaf.ROOT / "config/bulanci/codec_data.jsonl"
MATCHES = MANIFEST.with_name("matches.jsonl")


def load_records():
    return [json.loads(line) for line in MANIFEST.read_text().splitlines() if line.strip()]


def sources():
    return {row["source"] for row in load_records()}


def reference_bindings():
    scoped = defaultdict(set)
    public = defaultdict(set)
    for line in MATCHES.read_text().splitlines():
        if not line.strip():
            continue
        row = json.loads(line)
        for symbol, value in row["bindings"].items():
            scoped[row["source"], symbol].add(address(value))
            public[symbol].add(address(value))
    return scoped, public


def verify_all(objects, reserved=(), *, records=None):
    """Exclude missing objects and sections touching earlier verified credit."""
    pe = PEReader(leaf.reference_image())
    allowed = library_build.sources()
    scoped, public = reference_bindings()
    prior = [(address(r["va"]), address(r["va"]) + r["size"]) for r in reserved]
    units = {}
    seen = set()
    sections = []
    missing = excluded = relocations = end = 0
    rows = load_records() if records is None else records
    for row in sorted(rows, key=lambda r: address(r["va"])):
        source, index, size = row["source"], row["section"], row["size"]
        va = address(row["va"])
        require(source in allowed and type(index) is int and index > 0, "invalid codec source")
        require(type(size) is int and size > 0 and va >= end, "invalid or overlapping codec range")
        end = va + size
        require((source, index) not in seen, "duplicate codec section")
        seen.add((source, index))
        if source not in objects:
            missing += 1
            excluded += 1
            continue
        if source not in units:
            units[source] = parse(objects[source])
        sec = units[source].sections.get(index)
        require(sec and sec.name in (".rdata", ".data") and sec.size == len(sec.data) == size
                and sec.flags & 0x40 and not sec.flags & 0x20000000, "invalid codec data section")
        require(any(a <= va and end <= b and (flags & 0xa0000000) == (sec.flags & 0xa0000000)
                    for a, b, _, flags in pe.sections), "invalid codec PE range")
        require(any(t.name == row["symbol"] and t.name != sec.name and not t.value
                    for t in sec.symbols), "missing codec symbol")
        anchored = False
        for sym in sec.symbols:
            if sym.name == sec.name:
                continue
            refs = public[sym.name] if sym.storage == 2 else scoped[source, sym.name]
            if refs:
                require(refs == {va + sym.value}, "conflicting codec location " + sym.name)
                anchored = True
        require(anchored or (not sec.relocations and pe.data.count(sec.data) == 1),
                "unanchored codec section")
        data = bytearray(sec.data)
        bindings = row.get("bindings", {})
        require(isinstance(bindings, dict), "invalid codec bindings")
        used = set()
        previous = 0
        for rel in sorted(sec.relocations, key=lambda r: r.offset):
            require(rel.type == 6 and rel.offset >= previous, "invalid codec relocation")
            previous = rel.offset + 4
            sym = rel.symbol
            if sym.section == index:
                target = va + sym.value
            else:
                require(sym.name in bindings, "missing codec binding " + sym.name)
                used.add(sym.name)
                target = address(bindings[sym.name])
                target_section = units[source].sections.get(sym.section)
                code = target_section is None or bool(target_section.flags & 0x20)
                pe.read(target, 1, code)
                if not code:
                    # Several zlib tables reference a distinct section in the
                    # same object, including strings pooled by the linker.
                    require(not target_section.relocations and target_section.data and
                            pe.read(target - sym.value, target_section.size) == target_section.data,
                            "invalid codec data target " + sym.name)
            leaf.relocate(data, va, rel.offset, rel.type, target)
        require(used == set(bindings), "unused codec binding")
        require(data == pe.read(va, size), f"codec mismatch at {va:#x} in {source}")
        if any(a < end and va < b for a, b in prior):
            excluded += 1
            continue
        relocations += len(sec.relocations)
        sections.append(dict(va=va, size=size, kind="data", source=source,
                             section=index, symbol=row["symbol"]))
    return dict(sections=sections, data_bytes=sum(r["size"] for r in sections),
                summary=dict(data_sections=len(sections), relocations=relocations,
                             excluded=excluded, missing=missing))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    inputs = {path: leaf.compile_unit(leaf.ROOT / path) for path in sorted(sources())}
    result = verify_all(inputs)
    if args.json:
        print(json.dumps(result))
    else:
        print(f"Codec tables: {len(result['sections'])} sections, {result['data_bytes']} bytes, "
              f"{result['summary']['relocations']} relocations")
