"""Place VC8 /GR COMDATs using the layout from verify_rtti.py --write-link-layout.

The layout gives section starts. In a vftable COMDAT the public symbol is
four bytes later, after the pointer to the complete object locator.
"""

from collections import defaultdict
import json

import check_matches
from eh.coff import MetadataDefinitions, parse
from eh.vtables import extract
from pe_coff import relocate
import verify_crt


LAYOUT = check_matches.ROOT / "config/bulanci/link_rtti.jsonl"


def _layout():
    layout = {}
    for line in LAYOUT.read_text().splitlines():
        row = json.loads(line)
        name, va = row["symbol"], check_matches.number(row["va"])
        if (set(row) != {"symbol", "va"} or name in layout or
                not name.startswith(("??_7", "??_R")) or not 0 < va < 1 << 32 or va % 4):
            raise ValueError("Invalid RTTI placement " + name)
        layout[name] = va
    if not layout:
        raise ValueError("Empty RTTI layout")
    return layout


def _bodies(unit):
    """Only whole external functions without associated EH data can fold."""
    children = {s.associative for s in unit.sections.values() if not s.name.startswith(".debug")}
    for sym in unit.symbols.values():
        if sym.type != 32 or sym.storage != 2 or sym.value or sym.section <= 0:
            continue
        sec = unit.sections[sym.section]
        if (sec.name != ".text" or sec.selection not in (1, 2) or sec.index in children or
                any(r.symbol.storage not in (2, 105) for r in sec.relocations)):
            continue
        refs = tuple(sorted((r.offset, r.type, r.symbol.name) for r in sec.relocations))
        yield sym.name, (sec.data, refs)


def _fold(methods, bodies, slots, defaults):
    """Resolve equivalent methods, then the adjustor thunks that call them."""
    # Compare relocation targets by name until their final addresses are
    # known. A thunk can name a different copy of the same implementation.
    def target(name):
        name = defaults.get(name, name)
        return methods.get(name, name)

    def signature(name):
        data, refs = bodies[name]
        return data, tuple((off, kind, target(callee)) for off, kind, callee in refs)

    # Only independently placed functions may supply an address.
    placed = methods.keys() & bodies.keys()
    missing = {defaults.get(name, name) for name in slots} - methods.keys()
    while missing:
        groups = defaultdict(set)
        for owner in placed:
            groups[signature(owner)].add(methods[owner])
        resolved = {}
        for name in missing & bodies.keys():
            choices = groups[signature(name)]
            if len(choices) == 1:
                resolved[name], = choices
        if not resolved:
            raise ValueError("No unique implementation for " + ", ".join(sorted(missing)))
        methods.update(resolved)
        missing.difference_update(resolved)
    return {name: target(name) for name in slots}


def _collect(objects, sources, layout, methods):
    definitions = MetadataDefinitions("??_R", "??_7")
    copies = defaultdict(set)
    sections = {}
    slots = set()
    defaults = {}
    for source in sorted(sources):
        if source not in objects:
            raise ValueError("Missing RTTI object " + source)
        unit = parse(objects[source])
        definitions.collect(unit)
        for sym in unit.symbols.values():
            if sym.section > 0 and sym.name in layout:
                section = unit.sections[sym.section]
                if sym.name.startswith("??_R"):
                    expected = ".data" if sym.name.startswith("??_R0") else ".rdata$r"
                    if (sym.storage != 2 or sym.type or sym.value or section.selection != 2
                            or section.name != expected):
                        raise ValueError("Invalid RTTI definition " + sym.name)
                sections.setdefault(sym.name, (sym, section))
        for name, body in _bodies(unit):
            copies[name].add(body)
        # extract checks the complete vftable, locator and weak symbols.
        for table in extract(unit):
            if table.name not in layout:
                continue
            for slot in table.slots:
                slots.add(slot.target)
                if slot.fallback and slot.target not in methods:
                    if defaults.setdefault(slot.target, slot.fallback) != slot.fallback:
                        raise ValueError("Conflicting weak defaults for " + slot.target)

    conflicts = definitions.conflicts & layout.keys()
    if conflicts:
        raise ValueError("Conflicting RTTI definitions: " + ", ".join(sorted(conflicts)))
    missing = layout.keys() - sections.keys()
    if missing:
        raise ValueError("Missing RTTI definitions: " + ", ".join(sorted(missing)))
    bodies = {name: next(iter(group)) for name, group in copies.items() if len(group) == 1}
    return sections, _fold(methods, bodies, slots, defaults)


def contributions(objects):
    """Yield (section VA, relocated bytes, symbol) without consulting the PE."""
    layout = _layout()
    rows = {va: r for va, r in check_matches.submissions().items()
            if r["source"].startswith("src/bulanci/")}
    methods = {r["symbol"]: va for va, r in rows.items()}
    runtime = {r["symbol"]: check_matches.number(r["va"]) + r.get("symbol_offset", 0)
               for r in verify_crt.load_records() if r["symbol"] in ("??_7type_info@@6B@", "__purecall")}
    methods.update(runtime)
    sections, slots = _collect(objects, {r["source"] for r in rows.values()}, layout, methods)
    bindings = {name: layout[name] + sym.value for name, (sym, _) in sections.items()}
    bindings.update(runtime)
    bindings.update(slots)

    def resolve(rel):
        if rel.type != 6 or rel.addend or rel.offset % 4 or rel.symbol.name not in bindings:
            raise ValueError("Invalid RTTI reference to " + rel.symbol.name)
        return bindings[rel.symbol.name]

    end = 0
    for name, va in sorted(layout.items(), key=lambda item: item[1]):
        if va < end:
            raise ValueError("Overlapping RTTI placement " + name)
        _, section = sections[name]
        yield va, relocate(section, va, resolve), name
        end = va + section.size
