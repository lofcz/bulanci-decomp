"""Verify complete VC8 x86 RTTI data graphs against the reference PE."""

import itertools
import struct
from collections import Counter
from functools import cache

from eh.coff import Coff, parse
from eh.pe_rtti import build_index
from eh.throw_map import read, require, type_info_vtable, word

TYPE_VF = "??_7type_info@@6B@"
KINDS = (
    "TypeDescriptor",
    "BaseClassDescriptor",
    "BaseClassArray",
    "ClassHierarchyDescriptor",
    "CompleteObjectLocator",
)
_HEX_DIGITS = str.maketrans("0123456789abcdef", "ABCDEFGHIJKLMNOP")


def _encoded_number(value):
    """VC8 uses a sign prefix, short codes for 1..10, and A..P hex digits."""
    if value < 0:
        return "?" + _encoded_number(-value)
    if 1 <= value <= 10:
        return str(value - 1)
    return f"{value:x}".translate(_HEX_DIGITS) + "@"


@cache
def _vfptr_offsets():
    # A non-polymorphic base also has a displacement. Only actual locators
    # in the pinned PE identify the subobjects with a vfptr.
    offsets = {}
    for locator in build_index()["locators"].values():
        offsets.setdefault(locator["hierarchy"], set()).add(locator["offset"])
    return offsets


def _locator_suffixes(bases, offsets):
    """Propagate VC8 vfptr names up the verified nonvirtual base tree."""
    if len(offsets) == 1:
        return {next(iter(offsets)): "@"}
    inherited = {}
    i = 1
    while i < len(bases):
        fields, refs = bases[i]
        end = i + 1 + word(fields, 4)
        subtree = bases[i:end]
        child_offsets = offsets.intersection(word(raw, 8) for raw, _ in subtree)
        if child_offsets:
            owner = refs[0][8:-2]
            for offset, suffix in _locator_suffixes(subtree, child_offsets).items():
                require(offset not in inherited, "ambiguous inherited vfptr")
                inherited[offset] = owner, suffix
        i = end
    require(inherited.keys() == offsets, "missing inherited vfptr")
    # Only colliding unnamed vfptrs need their direct base qualifier. For
    # example, CMina inherits one each from CAnim and IDSUpdated.
    counts = Counter(suffix for _, suffix in inherited.values())
    require(all(s == "@" or n == 1 for s, n in counts.items()), "ambiguous locator suffix")
    return {
        offset: owner + suffix if counts[suffix] > 1 else suffix
        for offset, (owner, suffix) in inherited.items()
    }


def verify_rtti(obj, symbol, va, bindings=None):
    """Return one row per reachable COMDAT, root first, or raise ValueError.

    Local PE pointers route comparisons only. Every referenced metadata object
    must have its own definition and match in full, including cyclic references.
    No virtual function table or executable bytes are credited.
    """
    return _verify(4, obj, symbol, va, bindings)


def verify_hierarchy(obj, symbol, va, bindings=None):
    """Verify an independently located class hierarchy and its complete closure."""
    return _verify(3, obj, symbol, va, bindings)


def _verify(root_kind, obj, symbol, va, bindings):
    coff = obj if isinstance(obj, Coff) else parse(obj)
    require(
        isinstance(symbol, str) and symbol.startswith("??_R" + str(root_kind)),
        f"expected {KINDS[root_kind]}",
    )
    require(type(va) is int and va > 0, "invalid RTTI VA")
    names = Counter(s.name for s in coff.symbols.values())
    resolved = {k: int(v, 0) if isinstance(v, str) else v for k, v in (bindings or {}).items()}
    trusted = type_info_vtable()
    require(resolved.setdefault(TYPE_VF, trusted) == trusted, "conflicting type_info vtable")
    rows = {}
    visited = {}
    pending = [(symbol, va, root_kind)]
    while pending:
        name, address, kind = pending.pop()
        require(
            address and not address % 4 and resolved.setdefault(name, address) == address,
            f"conflicting or unaligned VA for {name}",
        )
        require(
            name.startswith("??_R" + str(kind)) and names[name] == 1,
            f"invalid or ambiguous RTTI reference {name}",
        )
        if name in visited:
            continue
        sym = coff.symbol(name)
        require(
            sym.section > 0 and not sym.value and not sym.type and sym.storage == 2,
            f"missing whole definition for {name}",
        )
        sec = coff.sections[sym.section]
        require(
            sec.name == (".data" if kind == 0 else ".rdata$r")
            and sec.selection == 2
            and sec.comdat
            and sec.flags & 0x40
            and sec.flags & 0xE0000020 == (0xC0000000 if kind == 0 else 0x40000000)
            and len(sec.data) == sec.size > 0,
            f"invalid RTTI COMDAT {name}",
        )
        require(
            len(sec.symbols) == 2
            and sym in sec.symbols
            and any(s.name == sec.name and s.storage == 3 and s.aux for s in sec.symbols),
            f"ambiguous section {sec.index}",
        )
        raw = sec.data
        pe = read(address, len(raw), b".data" if kind == 0 else b".rdata")
        refs = {}
        for rel in sec.relocations:
            target = rel.symbol
            require(
                rel.type == 6
                and not rel.addend
                and not rel.offset % 4
                and 0 <= rel.offset <= len(raw) - 4
                and word(raw, rel.offset) == 0
                and coff.symbols.get(rel.symbol_index) == target
                and rel.offset not in refs
                and target.storage == 2
                and not target.type
                and names[target.name] == 1,
                f"bad DIR32 in {name}",
            )
            refs[rel.offset] = target.name
        children = {}
        if kind == 4:
            require(
                len(raw) == 20 and not word(raw) and not word(raw, 8),
                "invalid complete object locator",
            )
            children = {12: 0, 16: 3}
        elif kind == 3:
            require(
                len(raw) == 16
                and word(raw) == 0
                and name.endswith("@@8")
                and word(raw, 8) > 0
                and refs.get(12) == "??_R2" + name[5:],
                "invalid class hierarchy",
            )
            children = {12: 2}
        elif kind == 2:
            # VC8 appends one zero byte after the array of DIR32 slots.
            require(len(raw) >= 5 and len(raw) % 4 == 1 and not raw[-1], "invalid base array")
            children = {site: 1 for site in range(0, len(raw) - 1, 4)}
        elif kind == 1:
            require(len(raw) == 28 and word(raw, 20) & 0x40, "invalid base descriptor")
            children = {0: 0, 24: 3}
        else:
            require(
                name.endswith("@8")
                and refs == {0: TYPE_VF}
                and raw[4:] == b"\0\0\0\0." + name[5:-2].encode("latin1") + b"\0",
                f"invalid type descriptor {name}",
            )
            vf = coff.symbol(TYPE_VF)
            require(not vf.section and not vf.value, "type_info vtable must be external")
        if kind:
            require(refs.keys() == children.keys(), f"incorrect pointer slots for {name}")
        if kind in (1, 4):
            td, hierarchy = (refs[k] for k in children)
            require(
                td[5:8] in ("?AV", "?AU") and td[8:-2] == hierarchy[5:-1],
                "type descriptor and hierarchy disagree",
            )
            if kind == 4:
                require(name.startswith("??_R4" + hierarchy[5:-1] + "6B"), "locator class mismatch")
            else:
                # The COMDAT key encodes all three signed PMD displacements and
                # the attributes. A class can have several distinct base records.
                fields = struct.unpack_from("<iiiI", raw, 8)
                key = "".join(_encoded_number(value) for value in fields)
                require(name == "??_R1" + key + hierarchy[5:], "base descriptor name mismatch")
        fixed = bytearray(raw)
        for offset, target in refs.items():
            if kind == 0:
                value = trusted
            else:
                value = word(pe, offset)
                pending.append((target, value, children[offset]))
            struct.pack_into("<I", fixed, offset, value)
        require(fixed == pe, f"RTTI byte mismatch for {name} at {address:#x}")
        require(sec.index not in rows, f"aliased RTTI section {sec.index}")
        rows[sec.index] = {
            "section": sec.index,
            "va": address,
            "size": len(raw),
            "verified": True,
            "symbol": name,
            "kind": KINDS[kind],
        }
        visited[name] = (raw, refs)

    ordered = sorted(rows.values(), key=lambda row: row["va"])
    for prev, cur in itertools.pairwise(ordered):
        require(prev["va"] + prev["size"] <= cur["va"], "overlapping RTTI sections")
    for name, (raw, refs) in visited.items():
        if not name.startswith("??_R3"):
            continue
        count = word(raw, 8)
        _, bases = visited[refs[12]]
        require(count == len(bases), "base count mismatch")
        root, root_refs = visited[bases[0]]
        require(
            root_refs[24] == name and word(root, 4) == count - 1 and word(root, 8) == 0,
            "invalid first base descriptor",
        )
        for i in range(count):
            base, links = visited[bases[4 * i]]
            contained = word(base, 4)
            require(
                i + contained < count and word(visited[links[24]][0], 8) == contained + 1,
                "invalid base subtree",
            )
    if root_kind == 4:
        locator, links = visited[symbol]
        hierarchy = links[16]
        suffix = symbol[len("??_R4" + hierarchy[5:-1] + "6B") :]
        _, bases = visited[visited[hierarchy][1][12]]
        ordered = [visited[bases[offset]] for offset in sorted(bases)]
        offsets = _vfptr_offsets().get(resolved[hierarchy], set())
        expected = _locator_suffixes(ordered, offsets)
        require(expected.get(word(locator, 4)) == suffix, "locator suffix mismatch")
    return list(rows.values())
