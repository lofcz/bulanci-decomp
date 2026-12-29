"""Place VC8 file-local data using COFF order, alignment and public map symbols.

LINK omits private data from /MAP. Never use an operand of the function
under comparison to determine the target of its own relocation.
"""
from collections import defaultdict
from pathlib import Path
import re

import verify_codec_data


def alignment(section):
    power = (section.flags >> 20) & 15
    if not 1 <= power <= 14:
        raise ValueError(f"Unknown COFF alignment for section {section.index}")
    return 1 << (power - 1)


def align(address, section):
    size = alignment(section)
    return (address + size - 1) & -size


def origin(section, symbols):
    starts = {symbols[t.name] - t.value for t in section.symbols if t.name in symbols}
    if len(starts) > 1:
        raise ValueError(f"Conflicting map symbols in {section.name} section {section.index}")
    return next(iter(starts), None)


def archive_start(group, mapped):
    """Work back from the first public symbol. Reject ambiguous prefix padding."""
    for i, (obj, section) in enumerate(group):
        start = origin(section, mapped[obj])
        if start is not None:
            break
    else:
        raise ValueError("No map anchor for codec data")
    choices = {start}
    for j in reversed(range(i)):
        section = group[j][1]
        boundary = alignment(group[j + 1][1])
        choices = {p for end in choices
                   for p in range(end - section.size - boundary + 1, end - section.size + 1)
                   if align(p, section) == p}
    if len(choices) != 1:
        raise ValueError("Ambiguous codec section placement")
    return choices.pop()


def place(group, start, mapped, private):
    cursor = start
    for obj, section in group:
        base = align(cursor, section)
        public = origin(section, mapped[obj])
        if public is not None and public != base:
            raise ValueError(f"{obj} section {section.index} at {base:#x}, map says {public:#x}")
        for symbol in section.symbols:
            if symbol.storage == 3 and symbol.name != section.name and symbol.type == 0:
                address = base + symbol.value
                if private[obj].setdefault(symbol.name, address) != address:
                    raise ValueError(f"Conflicting static {symbol.name} in {obj}")
        cursor = base + section.size
    return cursor


def private_symbols(pe, map_file, objects, order, mapped):
    """Return file-local bindings, independent of the function bytes and VAs."""
    private = defaultdict(dict)
    groups = {name: [] for name in (".rdata", ".data", ".bss")}
    for obj in order:
        sections = objects[obj].sections.values()
        refs = {r.symbol.section for s in sections if s.name == ".text"
                and any(t.name in mapped[obj] for t in s.symbols)
                for r in s.relocations if r.symbol.storage == 3}
        for s in sections:
            if s.name not in groups or not s.size:
                continue
            # /OPT:REF drops unused COMDATs. A file-local data COMDAT can
            # survive via a retained code section despite having no map entry.
            if not s.comdat or s.index in refs or origin(s, mapped[obj]) is not None:
                groups[s.name].append((obj, s))
    text = map_file.read_text(encoding="latin1")
    for name, group in groups.items():
        pattern = r"^ +([\da-f]+):([\da-f]+)\s+([\da-f]+)H\s+" + re.escape(name) + r"\s+DATA\b"
        (index, offset, length), = re.findall(pattern, text, re.M | re.I)
        start = pe.sections[int(index, 16) - 1][0] + int(offset, 16)
        if place(group, start, mapped, private) > start + int(length, 16):
            raise ValueError(f"Game data exceeds {name}")

    # Archive members enter in extraction order. The verified codec manifest
    # identifies that order, but all addresses come from this link's map.
    archives = defaultdict(list)
    for row in verify_codec_data.load_records():
        source = Path(row["source"])
        obj = source.with_suffix(".obj").name
        section = objects[obj].sections[row["section"]]
        if section.size != row["size"] or section.name not in (".rdata", ".data"):
            raise ValueError(f"Invalid codec contribution in {obj}")
        archives[source.parent.name, section.name].append((obj, section))
    for group in archives.values():
        place(group, archive_start(group, mapped), mapped, private)
    return private
