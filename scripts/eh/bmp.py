"""Identify BMP stream methods for vftable comparison, without reading any slot.

The original contains handwritten RGB555 loops. The two method *addresses*
are independently identifiable by calls to already matched functions. This
is evidence for the data pointers only, never for a match of the methods.
"""
import csv
import struct

from eh.throw_map import regions, require
import match_leaf as leaf
from verify_eh import owner_symbol, sites


SOURCE = "src/bulanci/CDSBmpImage.cpp"
TABLE = "??_7CDSBmpImage@@6BIDSStreamable@@@"
LOAD = "?Deserialize@CDSBmpImage@@UAEXPAVIDSStream@@@Z"
SAVE = "?Serialize@CDSBmpImage@@UAEXPAVIDSStream@@@Z"

# Only use engine calls shared by the retail and C++ paths. The latter also
# clears temporary scanlines before saving them, adding plane accesses.
EDGES = {
    LOAD: (0x434c20, 0x435c70, 0x436f40, 0x4360d0, 0x4360f0),
    SAVE: (0x436020, 0x432330, 0x4360d0, 0x4368d0, 0x4323d0, 0x436060, 0x425130, 0x42f720),
}


def candidates():
    # Ignore all namespace, class, label and calling convention guesses.
    base, text = regions()[b".text"]
    with (leaf.ROOT / "config/bulanci/ghidra_functions_dump.csv").open() as stream:
        for row in csv.DictReader(stream, delimiter=";"):
            start, size = int(row["address"], 16), int(row["size"], 16)
            offset = start - base
            if not (0 <= offset < offset + size <= len(text)):
                continue
            code = text[offset:offset + size]
            if code.endswith(b"\xc2\x04\x00"):
                yield start, code


def identify(coff, rows, owners):
    """Require one unique function with each ordered set of COFF call edges."""
    expected = {}
    for name, edges in EDGES.items():
        if not all(va in rows and owners.get(rows[va]["symbol"]) == va for va in edges):
            return {}
        owner = owner_symbol(coff, name)
        code = coff.sections[owner.section]
        require(owner.type == 32 and owner.storage == 2 and not owner.value
                and code.name == ".text" and code.selection == 1
                and code.data.endswith(b"\xc2\x04\x00"), "invalid BMP stream method")
        targets = {rows[va]["symbol"]: va for va in edges}
        targets[name] = None  # Recursive save of each type of temporary image.
        calls = []
        for rel in sites(code):
            if rel.symbol.name in targets:
                require(rel.type == 20 and not rel.addend and rel.offset
                        and code.data[rel.offset - 1] == 0xe8, "invalid BMP method call")
                calls.append(targets[rel.symbol.name])
        require(set(edges) <= set(calls) and calls.count(None) == (2 if name == SAVE else 0),
                "incomplete BMP call graph")
        expected[name] = calls

    found = {}
    for start, code in candidates():
        calls = []
        offset = code.find(b"\xe8")
        while 0 <= offset <= len(code) - 5:
            target = start + offset + 5 + struct.unpack_from("<i", code, offset + 1)[0]
            calls.append(None if target == start else target)
            offset = code.find(b"\xe8", offset + 1)
        for name, edges in EDGES.items():
            if [x for x in calls if x is None or x in edges] == expected[name]:
                require(name not in found, "ambiguous BMP call graph")
                found[name] = start
    require(len(set(found.values())) == 2, "missing or overlapping BMP call graphs")
    return found
