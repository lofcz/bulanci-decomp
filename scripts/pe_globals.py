"""Place the engine's initialized globals, callback tables and pooled literals.

engine_data.jsonl names the extents and their code anchors. link_globals.jsonl
adds the unreferenced ATL registrar pointers and the starts of the literal
pools. Each pool names the globals whose COFF relocations select its members.
"""
from collections import defaultdict
from dataclasses import replace
import json

import check_matches
import match_leaf
from eh.coff import parse
from pe_coff import relocate


CONFIG = check_matches.ROOT / "config/bulanci"


def _records():
    for path in ("engine_data.jsonl", "link_globals.jsonl"):
        yield from map(json.loads, (CONFIG / path).read_text().splitlines())


def _slice(section, symbol, size):
    """Split at symbol boundaries, since globals in one input section can move apart."""
    start = symbol.value
    end = start + size
    if (section.name not in (".data", ".rdata") or section.flags & 0x20000040 != 0x40
            or symbol.type or size <= 0 or end > len(section.data)
            or any(start < s.value < end for s in section.symbols)):
        raise ValueError(f"invalid global extent for {symbol.name}")
    relocs = []
    for rel in section.relocations:
        if rel.offset >= end or rel.offset + 4 <= start:
            continue
        if rel.type != 6 or not start <= rel.offset <= end - 4:
            raise ValueError(f"invalid global relocation in {symbol.name}")
        relocs.append(replace(rel, offset=rel.offset - start))
    return replace(section, data=section.data[start:end], size=size, relocations=relocs)


def _pools(rows, units, pieces, literals):
    # VC8 puts one literal in each COMDAT. Within a pool their order follows
    # the input sections (reversed for two arrays), with each section's own
    # alignment. A COMDAT selected by an earlier owner keeps that address.
    for row in rows:
        src = row["source"]
        va = check_matches.number(row["va"])
        targets = {rel.symbol.section: rel.symbol for name in row["pool"]
                   for rel in pieces[src, name][1].relocations
                   if rel.symbol.name.startswith("??_C@")}
        for index in sorted(targets, reverse=row.get("reverse", False)):
            sym = targets[index]
            if sym.name in literals:
                continue
            section = units[src].sections[index]
            power = section.flags >> 20 & 15
            if (section.name != ".rdata" or not section.comdat or sym.value
                    or section.relocations or not 1 <= power <= 14):
                raise ValueError(f"invalid literal section for {sym.name}")
            alignment = 1 << (power - 1)
            va = (va + alignment - 1) & -alignment
            pieces[src, sym.name] = va, section
            literals[sym.name] = va, section.data
            va += section.size


def definitions(objects: dict[str, bytes]):
    """Keep the owning translation unit for each selected global and pooled literal."""
    rows = list(_records())
    units = {src: parse(objects[src]) for src in {row["source"] for row in rows}}
    # A private name such as _lastPageImages may recur in another translation
    # unit. Public references, including the raster dispatcher, can cross units.
    addresses = defaultdict(set)
    entries = check_matches.submissions()
    for va, entry in entries.items():
        if entry["source"].startswith("src/"):
            addresses[entry["symbol"]].add(va)
            for name, value in entry["bindings"].items():
                addresses[entry["source"], name].add(value)
                addresses[name].add(value)

    def address(src, sym, name=None):
        name = name or sym.name
        values = addresses[src, name] if sym.storage == 3 else addresses[name]
        if len(values) != 1:
            raise ValueError(f"{src}: {len(values)} bindings for {name}")
        return next(iter(values))

    pieces = {}
    literals = {}
    folded = {}
    for row in rows:
        if "pool" in row:
            continue
        src, name = row["source"], row["symbol"]
        unit = units[src]
        sym = unit.symbol(name)
        if (src, name) in pieces:
            raise ValueError(f"{src}: duplicate global {name}")
        if "va" in row:
            va = check_matches.number(row["va"])
        else:
            anchor = unit.symbol(row.get("anchor", name))
            if anchor.section != sym.section:
                raise ValueError(f"{src}: {name} moved away from {anchor.name}")
            va = address(src, anchor) + sym.value - anchor.value
        section = _slice(unit.sections[sym.section], sym, row["size"])
        pieces[src, name] = va, section
        if name.startswith("??_C@"):
            literals[name] = va, section.data
        # A folded opcode can reuse the canonical address only while their
        # complete COMDATs, linked with the same dependencies, still agree.
        for alias, canonical in row.get("folded", {}).items():
            target = address(src, unit.symbol(alias), canonical)
            owner = entries[target]
            _, body = match_leaf.function(objects[src], target, alias, owner["bindings"])
            _, shared = match_leaf.function(objects[owner["source"]], target, canonical,
                                            owner["bindings"])
            if body != shared:
                raise ValueError(f"conflicting folded function {alias}")
            folded[src, alias] = target

    _pools((row for row in rows if "pool" in row), units, pieces, literals)

    end = 0
    for (src, name), (va, section) in sorted(pieces.items(), key=lambda item: item[1][0]):
        if va < end or va + section.size > 1 << 32:
            raise ValueError(f"invalid or overlapping global {name} at {va:#x}")
        end = va + section.size

        def resolve(rel):
            sym = rel.symbol
            if sym.name.startswith("??_C@"):
                if sym.name not in literals:
                    raise ValueError(f"{src}: missing literal placement for {sym.name}")
                target, data = literals[sym.name]
                if units[src].sections[sym.section].data != data:
                    raise ValueError(f"conflicting pooled definitions of {sym.name}")
                return target
            if (src, sym.name) in pieces:
                return pieces[src, sym.name][0]
            if (src, sym.name) in folded:
                return folded[src, sym.name]
            return address(src, sym)

        yield va, relocate(section, va, resolve), name, src


def contributions(objects: dict[str, bytes]):
    for va, data, name, _ in definitions(objects):
        yield va, data, name
