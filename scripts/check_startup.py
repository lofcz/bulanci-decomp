"""Verify VC8 initializer order in a linked PE and its /MAP file."""

import argparse
from itertools import groupby
from pathlib import Path
import re
import struct

import check_matches
import match_leaf as leaf
from eh.coff import parse
from eh.funcinfo import PEReader


ORDER = leaf.ROOT / "config/bulanci/startup.txt"


def initializers(obj, symbols):
    """Resolve one VC8 .CRT$XCU contribution against verified local functions."""
    section, = [s for s in obj.sections.values() if s.name == ".CRT$XCU"]
    if (section.flags != 0x40300040 or not section.size or
            section.size != len(section.data) or section.size != 4 * len(section.relocations)):
        raise ValueError("Invalid initializer section")
    data = bytearray(section.data)
    used = set()
    for i, ref in enumerate(sorted(section.relocations, key=lambda r: r.offset)):
        target = ref.symbol
        code = obj.sections.get(target.section)
        if (ref.type != 6 or ref.offset != i * 4 or ref.addend or
                target.value or target.type != 32 or target.storage != 3 or target.aux or
                not code or code.name != ".text$yc" or code.selection != 2 or
                not target.name.startswith("??__E") or obj.symbol(target.name) != target or
                target.name in used or target.name not in symbols):
            raise ValueError(f"Invalid initializer relocation at slot {i}")
        used.add(target.name)
        leaf.relocate(data, 0, ref.offset, ref.type, symbols[target.name])
    if used != symbols.keys():
        raise ValueError("Missing initializer relocation")
    return data


def verify_contributions(passed, objects, reserved):
    """Reconstruct the original array from object order and COFF relocations."""
    sentinels = {s["symbol"]: s["va"] for s in reserved
                 if s.get("kind") == "data" and s["size"] == 4 and
                 s.get("symbol") in ("___xc_a", "___xc_z")}
    start = sentinels["___xc_a"] + 4
    end = sentinels["___xc_z"]
    if start >= end or any(check_matches.number(s["va"]) < end and
                            check_matches.number(s["va"]) + s["size"] > start for s in reserved):
        raise ValueError("Invalid initializer bounds")
    by_object = {}
    for va, row in passed.items():
        if row["symbol"].startswith("??__E"):
            by_object.setdefault(row["source"], {})[row["symbol"]] = va
    data = bytearray()
    for unit in ORDER.read_text().splitlines():
        src = (Path("src/bulanci") / Path(unit).with_suffix(".cpp")).as_posix()
        data.extend(initializers(parse(objects[src]), by_object.pop(src)))
    if by_object or len(data) != end - start or data != PEReader(leaf.reference_image())(start, len(data)):
        raise ValueError("Initializer array differs from the original PE")
    section = dict(va=start, size=len(data), kind=".CRT$XCU")
    return dict(sections=[section], data_bytes=len(data), initializers=len(data) // 4)


def expected_table(live):
    pe = PEReader(leaf.reference_image())
    # The forward loop at 44c2df visits the pointers between null sentinels.
    table = struct.unpack("<261I", pe.read(0x47F214, 261 * 4))
    if table[0] or table[-1] or not all(table[1:-1]):
        raise ValueError("Unexpected reference initializer array")
    entries = check_matches.submissions(live)
    for va in table[1:-1]:
        if va not in entries:
            raise ValueError(f"Missing initializer {va:#x} in match manifest")
        entry = entries[va]
        yield Path(entry["source"]).with_suffix(".obj").name, entry["symbol"]


def verify(image, map_file, live=False):
    expected = list(expected_table(live))
    objects = [name for name, _ in groupby(obj for obj, _ in expected)]
    if len(set(objects)) != len(objects) or objects != ORDER.read_text().splitlines():
        raise ValueError("Object order disagrees with reference initializer ownership")

    text = map_file.read_text(errors="replace")
    parts = re.findall(r"([0-9a-f]+):([0-9a-f]+)\s+([0-9a-f]+)H\s+\.CRT\$XCU\s", text, re.I)
    if len(parts) != 1:
        raise ValueError("Expected a single .CRT$XCU contribution in the link map")
    section, offset, size = (int(field, 16) for field in parts[0])
    if size != len(expected) * 4:
        raise ValueError(f"Unexpected .CRT$XCU size {size:#x}")
    pe = PEReader(image)
    address = pe.sections[section - 1][0] + offset
    pointers = struct.unpack(f"<{len(expected)}I", pe.read(address, size))

    symbols = {}
    for line in text.splitlines():
        fields = line.split()
        if len(fields) >= 5 and fields[1].startswith("??__E"):
            obj = fields[-1].replace("\\", "/").split("/")[-1]
            symbols[obj, fields[1]] = int(fields[2], 16)
    for slot, (key, pointer) in enumerate(zip(expected, pointers)):
        if symbols.get(key) != pointer:
            raise ValueError(f"Slot {slot} points to {pointer:#x}, expected {key}")
    print(f"Verified {len(expected)} initializer pointers from {len(objects)} objects")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image", type=Path)
    parser.add_argument("map_file", type=Path)
    parser.add_argument("--live", action="store_true", help="Include local build ledgers")
    args = parser.parse_args()
    verify(args.image, args.map_file, args.live)
