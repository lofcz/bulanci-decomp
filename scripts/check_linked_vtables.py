"""Check VC8 function folding across all vftables proved by verify_rtti."""

import argparse
import json
from pathlib import Path
import struct

from eh.funcinfo import PEReader
from link_map import read_map
import match_leaf as leaf


def _address(symbols, name):
    entries = symbols.get(name, ())
    if len(entries) != 1:
        raise ValueError(f"Missing or ambiguous linked symbol {name}")
    (_, address), = entries
    return address


def verify(image, map_file, rtti):
    """Compare address sharing in both directions. No slot supplies a binding."""
    linked = PEReader(image)
    symbols = read_map(linked, map_file)
    reference = PEReader(leaf.reference_image())
    exact = {name for name, t in rtti["tables"].items() if t["status"] == "exact"}
    tables = [t for t in rtti["sections"] if t["kind"] == "vftable"]
    if not exact or len(tables) != len(exact) or {t["symbol"] for t in tables} != exact:
        raise ValueError("Missing or duplicate exact vftable sections")

    forward, reverse = {}, {}
    slots = 0
    for table in tables:
        name = table["symbol"]
        original = rtti["tables"][name]["va"]
        size = table["size"] - 4
        if original != table["va"] + 4 or size <= 0 or size % 4:
            raise ValueError(f"Invalid vftable extent for {name}")
        address = _address(symbols, name)
        locator, = struct.unpack("<I", linked.read(address - 4, 4))
        if locator != _address(symbols, "??_R4" + name[4:]):
            raise ValueError(f"Wrong linked object locator for {name}")
        expected = reference.read(original, size)
        actual = linked.read(address, size)
        for offset in range(0, size, 4):
            src, = struct.unpack_from("<I", expected, offset)
            dst, = struct.unpack_from("<I", actual, offset)
            linked.read(dst, 1, True)
            if forward.setdefault(src, dst) != dst:
                raise ValueError(f"{name}+{offset:#x} splits retail target {src:#x} "
                                 f"between {forward[src]:#x} and {dst:#x}")
            if reverse.setdefault(dst, src) != src:
                raise ValueError(f"{name}+{offset:#x} merges retail targets "
                                 f"{reverse[dst]:#x} and {src:#x} at {dst:#x}")
            slots += 1
    return dict(tables=len(tables), slots=slots, targets=len(forward))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image", type=Path)
    parser.add_argument("map_file", type=Path)
    parser.add_argument("rtti", type=Path, help="JSON report from verify_rtti.py --json")
    args = parser.parse_args()
    result = verify(args.image, args.map_file, json.loads(args.rtti.read_text()))
    print("Verified {slots} slots in {tables} exact vftables, {targets} distinct targets".format(**result))
