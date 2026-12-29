"""Comparison-only aliases for VC8 destructors folded into checked owners."""

from collections import defaultdict

import match_leaf as leaf


def _signature(coff, sym, associated, trust):
    from verify_eh import sites

    sec = coff.sections.get(sym.section)
    if (
        not sec
        or sec.selection not in (1, 2)
        or sec.index in associated
        or sym.storage != 2
        or sym.type != 32
        or sym.value
        or sec.flags & 0x60000020 != 0x60000020
        or [s for s in sec.symbols if s.type == 32] != [sym]
    ):
        return None
    refs = []
    for rel in sites(sec):
        target = rel.symbol
        value = 4 if target.section and target.name.startswith("??_7") else 0
        if (
            target.name not in trust
            or target.storage != 2
            or target.section < 0
            or rel.addend
            or any(sec.data[rel.offset : rel.offset + 4])
            or (rel.type == 20 and (target.type != 32 or target.value))
            or (rel.type == 6 and (target.type or target.value != value))
        ):
            return None
        refs.append((rel.offset, rel.type, target.name))
    return sym.name[-8:], sec.data, tuple(refs)


def folds(rows, objects, trust):
    """Map aliases to owner names for EH comparison after successful parent replay."""
    from verify_eh import number, parsed

    units = defaultdict(dict)
    references = defaultdict(set)
    for va, row in rows.items():
        units[row["source"]][row["symbol"]] = va
        for name, addr in row["bindings"].items():
            references[name].add(number(addr))

    copies = defaultdict(set)
    owners = {}
    for source, unit in units.items():
        coff = parsed(objects(source) if callable(objects) else objects[source])
        associated = {
            s.associative for s in coff.sections.values() if not s.name.startswith(".debug")
        }
        for sym in coff.symbols.values():
            name = sym.name
            if not name.startswith("??1") or not name.endswith(("@@UAE@XZ", "@@QAE@XZ")):
                continue
            if not sym.section and sym.storage == 2 and sym.type == 32 and not sym.value:
                continue
            copies[name].add(_signature(coff, sym, associated, trust))
            if name in unit:
                owners[name] = unit[name]

    groups = defaultdict(list)
    for name, signatures in copies.items():
        if len(signatures) == 1 and None not in signatures:
            groups[next(iter(signatures))].append(name)

    aliases = {}
    for (_, data, refs), names in groups.items():
        peers = [n for n in names if n in owners]
        if len(peers) != 1:
            continue
        owner = peers[0]
        va = owners[owner]
        row = rows[va]
        if trust.get(owner) != va or references[owner] - {va} or row["size"] != len(data):
            continue
        if any(references[t] != {trust[t]} or t not in row["bindings"] for _, _, t in refs):
            continue
        fixed = bytearray(data)
        for off, kind, target in refs:
            leaf.relocate(fixed, va, off, kind, trust[target])
        if fixed == leaf.original(va, len(data)):
            for name in names:
                if name not in trust and not references[name] - {va}:
                    aliases[name] = owner
    return aliases
