"""Verify VC8 initialized data reached from passing game and engine functions.

An anchor is a relocation in a verified code section. For adjacent globals
without their own anchor, use their offset from a named anchor in the same
COFF section. Resolve literals independently of the bytes of the pointer array.
"""
import argparse
from collections import defaultdict
import json

import check_matches
import verify_engine_data_atl as atl
import verify_engine_data_raster as raster
from eh.coff import parse
from eh.funcinfo import PEReader
from verify_crt import address, leaf, require
from verify_engine_data_pixels import pixel_bindings


MANIFEST = leaf.ROOT / "config/bulanci/engine_data.jsonl"

# Shared by emptyFilePath, the controls' fallback and game text IDs 0 and 98.
# The two zero bytes alone cannot identify a unique pool address.
POOL = {"??_C@_11LOCGONAA@?$AA?$AA@": 0x47f668}


def load_records():
    rows = [json.loads(line) for line in MANIFEST.read_text().splitlines() if line.strip()]
    rows.extend(dict(source=atl.SOURCE, symbol=name, size=4) for name in atl.SYMBOLS)
    return rows


def sources():
    return {row["source"] for row in load_records()}


def external_anchor(row, passed, objects, units):
    """Prove a public data definition from a matched caller in another unit."""
    va = address(row["caller"])
    owner = passed.get(va)
    src, name = row["source"], row["symbol"]
    if not owner or src not in units or owner["source"] not in units:
        return set()
    caller = owner["source"]
    definition = units[src].symbol(name)
    reference = units[caller].symbol(name)
    require(src != caller and "anchor" not in row and definition.storage == reference.storage == 2
            and definition.type == reference.type == 0 and definition.section > 0
            and not reference.section and not reference.value, "invalid external data linkage " + name)
    proc = units[caller].symbol(owner["symbol"])
    section = units[caller].sections[proc.section]
    refs = [r for r in section.relocations if r.symbol == reference]
    require(refs and all(r.type == 6 and 0 <= r.addend < row["size"] for r in refs)
            and sorted(r.addend for r in refs) == row["offsets"], "invalid external data loads " + name)
    _, code = leaf.function(objects[caller], va, owner["symbol"], owner["bindings"])
    require(code == leaf.original(va, owner["size"]), "unverified external caller")
    return {address(owner["bindings"][name])}


def literal_address(unit, sym, readonly, previous=None):
    section = unit.sections[sym.section]
    require(section.name == ".rdata" and section.comdat and not section.relocations
            and section.size and not sym.value, "invalid pooled literal")
    if sym.name in POOL:
        return POOL[sym.name]
    if previous is not None:
        # VC8 lays out the nonempty scan-code names backwards. "Esc" is
        # unique, so later one-character names need no guessed bindings.
        return previous - ((section.size + 3) & ~3)
    base, data = readonly
    first = data.find(section.data)
    while first >= 0 and first % 4:
        first = data.find(section.data, first + 1)
    require(first >= 0, "missing pooled literal " + sym.name)
    other = data.find(section.data, first + 1)
    while other >= 0 and other % 4:
        other = data.find(section.data, other + 1)
    require(other < 0, "ambiguous pooled literal " + sym.name)
    return base + first


def verify_all(passed, objects, reserved=(), *, records=None):
    pe = PEReader(leaf.reference_image())
    readonly = next((lo, pe(lo, hi - lo)) for lo, hi, _, flags in pe.sections
                    if flags & 0xe0000000 == 0x40000000)
    rows = load_records() if records is None else records
    sources = {r["source"] for r in rows}
    sources.update(passed[address(r["caller"])]["source"] for r in rows
                   if "caller" in r and address(r["caller"]) in passed)
    units = {s: parse(objects[s]) for s in sources if s in objects}
    grids = {}
    if raster.SOURCE in units and raster.DISPATCH in passed and raster.CALLER in objects:
        anchors = raster.dispatcher_anchors(objects[raster.CALLER], passed[raster.DISPATCH])
        _, grids = raster.verify_tables(units[raster.SOURCE], anchors)
    definitions = {(src, sym.name): unit.sections[sym.section]
                   for src, unit in units.items() for sym in unit.symbols.values()
                   if sym.section > 0 and sym.type == 0x20 and sym.storage in (2, 3)}
    references = defaultdict(set)
    targets = defaultdict(set)
    for va, row in passed.items():
        src = row["source"]
        targets[row["symbol"]].add(va)
        section = definitions.get((src, row["symbol"]))
        if section and row["bindings"]:
            for rel in section.relocations:
                name = rel.symbol.name
                if rel.type == 6 and name in row["bindings"]:
                    references[src, name].add(address(row["bindings"][name]))
        for name, value in row["bindings"].items():
            if name.startswith("??_7"):
                targets[name].add(address(value))

    prior = [(address(r["va"]), address(r["va"]) + r["size"]) for r in reserved]
    spans = {}
    seen = set()
    registrar = []
    scan = None
    missing = excluded = relocations = 0

    def claim(va, source, sym, data, writable):
        nonlocal excluded
        end = va + len(data)
        require(any(lo <= va < end <= hi and bool(flags & 0x80000000) == writable
                    for lo, hi, _, flags in pe.sections), "engine data permissions " + sym)
        require(data == pe(va, len(data)), f"engine data mismatch at {va:#x} in {source}")
        if va in spans:
            require(spans[va]["symbol"] == sym and spans[va]["size"] == len(data),
                    f"conflicting engine symbols at {va:#x}")
            return False
        if any(lo < end and va < hi for lo, hi in prior):
            excluded += 1
            return False
        spans[va] = dict(va=va, size=len(data), kind="data", source=source, symbol=sym)
        return True

    for row in rows:
        src, name, size = row["source"], row["symbol"], row["size"]
        key = src, name
        require(type(size) is int and size > 0, "invalid engine symbol size " + name)
        require(key not in seen, "duplicate engine symbol " + name)
        seen.add(key)
        if src == atl.SOURCE:
            require(name in atl.SYMBOLS and size == 4, "invalid ATL registrar member")
            registrar.append(name)
            continue
        if src == raster.SOURCE:
            if not grids:
                missing += 1
                excluded += 1
                continue
            require(name in grids, "unknown raster grid " + name)
            va, data, count = grids[name]
            require(size == len(data), "invalid raster grid extent")
            if claim(va, src, name, data, True):
                relocations += count
            continue
        anchor = row.get("anchor", name)
        refs = (external_anchor(row, passed, objects, units) if "caller" in row
                else references[src, anchor])
        if not refs:
            missing += 1
            excluded += 1
            continue
        require(len(refs) == 1, "conflicting engine anchor " + anchor)
        unit = units[src]
        sym, bound = unit.symbol(name), unit.symbol(anchor)
        require(sym.section == bound.section and sym.section > 0, "invalid engine data anchor")
        sec = unit.sections[sym.section]
        va = next(iter(refs)) + sym.value - bound.value
        require(not references[key] or references[key] == {va}, "conflicting engine location")
        end = min((s.value for s in sec.symbols if s.value > sym.value), default=sec.size)
        if "next" in row:
            # A different section start can put alignment bytes before the
            # following symbol in the object only. Require its own PE anchor.
            following = unit.symbol(row["next"])
            locations = references[src, following.name]
            if not locations:
                missing += 1
                excluded += 1
                continue
            code = sec.flags >> 20 & 15
            require(1 <= code <= 14, "invalid COFF alignment")
            alignment = 1 << (code - 1)
            stop = sym.value + size
            require(following.section == sec.index and following.value == end
                    and locations == {va + size} and stop <= end < stop + alignment
                    and not end % alignment and not any(sec.data[stop:end])
                    and not any(stop <= r.offset < end for r in sec.relocations),
                    "invalid engine data alignment " + name)
            end = stop
        require(sym.value + size == end
                and sec.name in (".data", ".rdata") and sec.flags & 0x40
                and not sec.flags & 0x20000000 and len(sec.data) == sec.size,
                "invalid engine symbol range " + name)
        data = bytearray(sec.data[sym.value:end])
        literals = []
        aliases = dict(row.get("folded", {}))
        callbacks = {}
        if "callbacks" in row:
            require(row["callbacks"] == "PixelOps" and src == "src/bulanci/CDSImage.cpp"
                    and name == "?pixelOps_004b0070@@3PAUPixelOps@@A", "unknown callback table")
            callbacks = pixel_bindings(unit)
        cursor = None
        count = previous = 0
        for rel in sorted(sec.relocations, key=lambda x: x.offset):
            pos = rel.offset - sym.value
            if pos + 4 <= 0 or pos >= size:
                continue
            require(previous <= pos <= size - 4 and rel.type == 6 and not rel.addend,
                    "invalid engine relocation")
            previous = pos + 4
            target = rel.symbol
            if target.name.startswith("??_C@"):
                value = literal_address(unit, target, readonly, cursor)
                if row.get("reverse_pool") and target.name not in POOL:
                    cursor = value
                literals.append((value, src, target.name, unit.sections[target.section].data, False))
            elif target.section == sec.index:
                value = va - sym.value + target.value
            elif target.name in callbacks:
                value = callbacks.pop(target.name)
                require(not targets[target.name] or targets[target.name] == {value},
                        "conflicting callback address " + target.name)
            else:
                canonical = aliases.pop(target.name, target.name)
                if not targets[canonical]:
                    # The target can temporarily drop out during a live rebuild.
                    missing += 1
                    excluded += 1
                    break
                require(len(targets[canonical]) == 1, "conflicting engine target " + canonical)
                value = next(iter(targets[canonical]))
                if canonical != target.name:
                    # A second callback may fold into an already matched body.
                    # Rebuild its entire COMDAT with the canonical bindings.
                    owner = passed[value]
                    _, code = leaf.function(objects[src], value, target.name, owner["bindings"])
                    require(code == leaf.original(value, owner["size"]),
                            "different folded callback " + target.name)
            leaf.relocate(data, va, pos, rel.type, value)
            count += 1
        else:
            require(not aliases, "unused folded engine callback")
            require(not callbacks, "unused engine callback binding")
            if claim(va, src, name, data, bool(sec.flags & 0x80000000)):
                relocations += count
                for literal in literals:
                    claim(*literal)
            if src == atl.KEYBOARD and name == atl.SCAN_CODES:
                scan = va, {sym: (pos, text) for pos, _, sym, text, _ in literals}

    if registrar:
        tokens = atl.verify_tokens(units, objects, passed, scan, readonly, literal_address)
        for name in registrar:
            if not tokens:
                missing += 1
                excluded += 1
                continue
            va, data, literal = tokens[name]
            if claim(va, atl.SOURCE, name, data, False):
                relocations += 1
                if literal:
                    claim(*literal)
    sections = sorted(spans.values(), key=lambda s: s["va"])
    for a, b in zip(sections, sections[1:]):
        require(a["va"] + a["size"] <= b["va"], "overlapping engine data")
    return dict(sections=sections, data_bytes=sum(r["size"] for r in sections),
                summary=dict(data_sections=len(sections), relocations=relocations,
                             missing=missing, excluded=excluded))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--live", action="store_true")
    parser.add_argument("-j", type=int, default=3)
    args = parser.parse_args()
    records = load_records()
    entries = {va: r for va, r in check_matches.submissions(args.live).items()
               if r["source"].startswith("src/")}
    objects = {}
    errors = check_matches.verify(entries, args.j, objects=objects)
    for source in sorted({r["source"] for r in records} - objects.keys()):
        check_matches.check_unit((source, {}), objects=objects)
    result = verify_all({va: r for va, r in entries.items() if va not in errors}, objects,
                        records=records)
    if args.json:
        print(json.dumps(result))
    else:
        print(f"Engine data: {result['data_bytes']} bytes", result["summary"])
    raise SystemExit(bool(result["summary"]["missing"]))
