"""Verify the five i386 data arrays and optionally link that same object for the live test."""

import argparse
import csv
import hashlib
import json
from pathlib import Path
import re
import struct
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "scripts"))
import match_leaf as leaf
from eh.coff import parse
from eh.funcinfo import PEReader

# Table name, callback method, original IDSImage::BlitDispatch load, first destination.
MODES = (
    ("opaque", "Copy", 0x436A89, 3),
    ("keyed", "CopyKeyed", 0x436C02, 4),
    ("opacity", "Blend", 0x436B5E, 4),
    ("mask", "BlendMask", 0x436BAE, 4),
    ("maskOpacity", "BlendMaskOpacity", 0x436B0C, 4),
)


def kernels():
    # The original emits each family in format order. Check that the independent
    # function ranges account for the entire region, including alignment bytes.
    cursor = 0x43CE50
    with (leaf.ROOT / "config/bulanci/ghidra_functions_dump.csv").open() as source:
        for row in csv.DictReader(source, delimiter=";"):
            address = int(row["address"], 16)
            if not 0x43CE50 <= address < 0x445740:
                continue
            end = address + int(row["size"], 16)
            if address != cursor or leaf.original(end - 1, 1) != b"\xc3":
                raise ValueError(f"Invalid kernel extent at {address:x}")
            cursor = (end + 15) & ~15
            if cursor > end and leaf.original(end, cursor - end) != b"\xcc" * (cursor - end):
                raise ValueError(f"Unexpected padding after {address:x}")
            yield address
    if cursor != 0x445740:
        raise ValueError("Incomplete raster code ranges")


def verify(data):
    pe = PEReader(leaf.reference_image())
    obj = parse(data)
    section, = (s for s in obj.sections.values() if s.name == ".data" and s.size)
    if len(section.data) != 1280 or len(section.relocations) != 112:
        raise ValueError("Unexpected dispatch array sizes")
    targets = {}
    ranges = iter(kernels())
    for i, (name, method, site, first) in enumerate(MODES):
        symbol, = (s for s in section.symbols if s.name.startswith(f"?{name}@CDSRasterBlit@@3"))
        base, = struct.unpack_from("<I", leaf.original(site, 7), 3)
        if symbol.value != 256 * i or base != 0x4B08C8 + symbol.value:
            raise ValueError(f"Incorrect offset for {name}")
        for src in range(7):
            for dst in range(first, 7):
                targets[method, src, dst] = next(ranges)
    if next(ranges, None) is not None:
        raise ValueError("Unassigned kernel")

    result = bytearray(section.data)
    rows = {}
    for rel in section.relocations:
        sym = rel.symbol
        # VC8 non-type template arguments encode zero as A@ and 1..7 as 0..6.
        match = re.fullmatch(r"\?(\w+)@\?\$Blit@\$0(A@|[0-5])\$0([2-5])@CDSRasterBlit@@SAX.+", sym.name)
        if not match or rel.type != 6 or rel.addend or rel.offset % 4 or rel.offset in rows:
            raise ValueError(f"Invalid DIR32 at {rel.offset:x} for {sym.name}")
        if sym.section <= 0 or sym.type != 0x20 or not obj.sections[sym.section].data:
            raise ValueError(f"Missing definition for {sym.name}")
        method, x, y = match.groups()
        target = targets.pop((method, 0 if x == "A@" else int(x) + 1, int(y) + 1))
        leaf.relocate(result, 0x4B08C8, rel.offset, rel.type, target)
        rows[rel.offset] = target, sym.name
    if targets or result != pe.read(0x4B08C8, 1280):
        raise ValueError("Relocated dispatch data differs from the original")
    print("Matched 1,280 dispatch data bytes, 112 defined callbacks and 208 null slots")
    return rows


def linked_layout(directory, rows):
    """Resolve the actual executable's callbacks independently of DLL placement."""
    data = (directory / "bulanci.exe").read_bytes()
    table = (directory / "bulanci.map").read_text(encoding="latin1")
    pe = PEReader(data)
    header, = struct.unpack_from("<I", data, 60)
    timestamp, = struct.unpack_from("<I", data, header + 8)
    base, = struct.unpack_from("<I", data, header + 52)
    stamp = re.search(r"Timestamp is ([0-9a-fA-F]+)", table)
    if not stamp or int(stamp[1], 16) != timestamp:
        raise ValueError("Executable and map timestamps differ")
    symbols = {parts[1]: int(parts[2], 16) for line in table.splitlines()
               if len(parts := line.split()) >= 4 and re.fullmatch(r"\w{4}:\w{8}", parts[0])
               and re.fullmatch(r"[a-fA-F0-9]{8}", parts[2])}

    def address(prefix):
        va, = (v for k, v in symbols.items() if k.startswith(prefix))
        pe.read(va, 1, code=True)
        return va - base

    grids = []
    for name, *_ in MODES:
        va, = (v for k, v in symbols.items() if k.startswith(f"?{name}@CDSRasterBlit@@3"))
        grids.append(va - base)
    targets = []
    for mode, grid in enumerate(grids):
        for i, va in enumerate(struct.unpack("<64I", pe.read(base + grid, 256))):
            slot = mode * 64 + i
            row = rows.get(4 * slot)
            if va != (symbols[row[1]] if row else 0):
                raise ValueError(f"Unexpected linked callback at slot {slot}")
            if va:
                pe.read(va, 1, code=True)
            targets.append(va - base if va else None)
    # The LUT pointer is zero-initialized storage. Check its runtime contents in audit.js.
    return dict(sha256=hashlib.sha256(data).hexdigest(), grids=grids, targets=targets,
                init=address("?InitAlphaBlendLut@CDSApp@@"), lut=symbols["_DAT_004b84f8"] - base,
                dispatch=address("?BlitDispatch@IDSImage@@"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tsv", type=Path)
    parser.add_argument("--dll", type=Path, help="existing temporary build directory")
    parser.add_argument("--linked", type=Path, help="directory with bulanci.exe and bulanci.map")
    args = parser.parse_args()
    if args.dll:
        sys.path.insert(0, str(leaf.ROOT / "scripts/frida"))
        import image_probe
        image_probe.build(leaf, args.dll, "reference", "CDSRasterBlit", {},
                          adapter=HERE / "reference.cpp", jobs=1)
        data = (args.dll / "CDSRasterBlit.obj").read_bytes()
    else:
        data = leaf.compile_unit(leaf.ROOT / "src/bulanci/CDSRasterBlit.cpp")
    rows = verify(data)
    if args.linked:
        layout = linked_layout(args.linked, rows)
        if args.dll:
            (args.dll / "linked.json").write_text(json.dumps(layout))
        print("Checked all 320 linked slots in", layout["sha256"])
    if args.tsv:
        with args.tsv.open("w") as out:
            print("mode", "source", "destination", "va", "symbol", sep="\t", file=out)
            for i in range(320):
                address, name = rows.get(4 * i, (0, ""))
                print(MODES[i // 64][0], i // 8 % 8, i % 8, f"{address:08x}", name, sep="\t", file=out)


if __name__ == "__main__":
    main()
