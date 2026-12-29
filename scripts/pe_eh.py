"""Link VC8 exception handlers, their FuncInfo tables and shared throw records.

The layout identifies parent functions by VA in matches.jsonl. COFF supplies
the associations and every interior label, including the inline catches.
Regenerate the layout with verify_eh.py --rtti --write-link-layout.
"""

from collections import defaultdict
import json
import re

import check_matches
from eh.coff import parse
from eh.handlers import registered_symbols
from pe_coff import relocate


LAYOUT = check_matches.ROOT / "config/bulanci/link_eh.jsonl"
HANDLER = "__ehhandler$"
METADATA = ("__TI", "__CT", "??_R0")


def symbol_key(source, name):
    # VC8 puts a hash of the absolute source path in anonymous namespaces.
    # Scope those names to the same translation unit across checkouts.
    return re.sub(r"@\?A0x[0-9a-fA-F]{8}@", f"@?A({source})@", name)


def placements(rows, records):
    """Group contributions by object and resolve shared names before relocation."""
    groups = defaultdict(list)
    symbols = {row["symbol"]: va for va, row in rows.items()}
    parents = {va for va, row in rows.items() if HANDLER + row["symbol"] in row["bindings"]}
    for record in records:
        if record.keys() == {"parent", "code", "data"}:
            va = int(record["parent"], 0)
            if va not in parents:
                raise ValueError(f"unknown or duplicate EH owner at {va:#x}")
            parents.remove(va)
            row = rows[va]
            groups[row["source"]].append((va, row["symbol"], int(record["code"], 0),
                                          int(record["data"], 0)))
        elif record.keys() in ({"symbol", "va"}, {"symbol", "va", "source"}):
            name, va = record["symbol"], int(record["va"], 0)
            if name in symbols or name.startswith(METADATA) != ("source" in record):
                raise ValueError("invalid or duplicate EH symbol " + name)
            symbols[name] = va
            if "source" in record:
                groups[record["source"]].append((va, name, None, None))
        else:
            raise ValueError("invalid EH placement")
    if parents:
        raise ValueError(f"missing EH placement for {min(parents):#x}")
    for row in rows.values():
        for name, va in row["bindings"].items():
            if name.startswith("__TI") and symbols.get(name) != va:
                raise ValueError("missing or misplaced throw record " + name)
    return groups, symbols


def link_unit(source, raw, entries, rows, symbols):
    """Link one object. Keep static symbols local to the owning COMDAT group."""
    coff = parse(raw)
    registered = set(registered_symbols(coff))
    for va, name, code_va, data_va in entries:
        owner = coff.symbol(name)
        primary = coff.sections[owner.section]
        if code_va is None:
            kind = ".data" if name.startswith("??_R0") else ".xdata$x"
            if (not name.startswith(METADATA) or primary.name != kind
                    or primary.selection != 2 or owner.value or owner.storage != 2 or owner.type):
                raise ValueError("invalid throw COMDAT " + name)
            sections = [(primary, va)]
        else:
            handler = coff.symbol(HANDLER + name)
            if handler not in registered:
                raise ValueError("unregistered EH handler for " + name)
            info = coff.symbol("__ehfuncinfo$" + name)
            code, data = coff.sections[handler.section], coff.sections[info.section]
            if (primary.name != ".text" or owner.value or primary.size != rows[va]["size"]
                    or code.name != ".text$x" or data.name != ".xdata$x"
                    or not code.associative == data.associative == primary.index
                    or handler.value >= code.size or info.value + 36 > data.size
                    or code_va + handler.value != rows[va]["bindings"][handler.name]):
                raise ValueError("invalid EH association for " + name)
            sections = [(code, code_va), (data, data_va)]
        bases = {primary.index: va}
        bases.update((section.index, address) for section, address in sections)

        def resolve(rel):
            target = rel.symbol
            if target.section in bases:
                if target.value >= coff.sections[target.section].size:
                    raise ValueError("out-of-range EH label " + target.name)
                return bases[target.section] + target.value
            key = symbol_key(source, target.name)
            if target.storage != 2 or target.value or key not in symbols:
                raise ValueError("unresolved EH symbol " + target.name)
            return symbols[key]

        for section, base in sections:
            yield base, relocate(section, base, resolve), f"{section.name} {name}"


def contributions(objects):
    """Yield disjoint (VA, bytes, description) spans from fresh VC8 objects."""
    rows = {va: r for va, r in check_matches.submissions().items()
            if r["source"].startswith("src/bulanci/")}
    groups, symbols = placements(rows, map(json.loads, LAYOUT.read_text().splitlines()))
    spans = []
    for source, entries in groups.items():
        spans.extend(link_unit(source, objects[source], entries, rows, symbols))
    end = 0
    for va, data, description in sorted(spans):
        if va < end or va + len(data) > 1 << 32:
            raise ValueError(f"invalid or overlapping EH section at {va:#x}")
        end = va + len(data)
        yield va, data, description
