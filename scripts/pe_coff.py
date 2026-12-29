"""Place intact i386 COFF sections at their recovered virtual addresses."""

import check_matches
import match_leaf


def relocate(section, va, resolve):
    """Resolve each symbol before applying its COFF addend, once per site."""
    if not section.data or len(section.data) != section.size:
        raise ValueError(f"{va:#x}: missing or incomplete {section.name}")
    data = bytearray(section.data)
    previous_end = 0
    for rel in sorted(section.relocations, key=lambda ref: ref.offset):
        if rel.offset < previous_end or rel.offset + 4 > len(data):
            raise ValueError(f"{va:#x}: invalid relocation at +{rel.offset:#x}")
        target = resolve(rel)
        if type(target) is not int or not 0 <= target < 1 << 32:
            raise ValueError(f"{va:#x}: invalid binding for {rel.symbol.name}")
        match_leaf.relocate(data, va, rel.offset, rel.type, target)
        previous_end = rel.offset + 4
    return bytes(data)


def functions(objects):
    """Link the game and codecs using their committed COMDAT placement records."""
    for va, row in check_matches.submissions().items():
        name, code = match_leaf.function(objects[row["source"]], va, row["symbol"],
                                         row["bindings"])
        if len(code) != row["size"]:
            raise ValueError(f"{va:#x}: size changed for {name} in {row['source']}")
        yield va, code, name
