"""Verify the five i386 data arrays and optionally link that same object for the live test."""

import argparse
import csv
from pathlib import Path
import re
import struct
import subprocess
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tsv", type=Path)
    parser.add_argument("--dll", type=Path, help="existing temporary build directory")
    args = parser.parse_args()
    data = leaf.compile_unit(leaf.ROOT / "src/bulanci/CDSRasterBlit.cpp")
    rows = verify(data)
    if args.tsv:
        with args.tsv.open("w") as out:
            print("mode", "source", "destination", "va", "symbol", sep="\t", file=out)
            for i in range(320):
                address, name = rows.get(4 * i, (0, ""))
                print(MODES[i // 64][0], i // 8 % 8, i % 8, f"{address:08x}", name, sep="\t", file=out)
    if args.dll:
        (args.dll / "raster.obj").write_bytes(data)
        (args.dll / "reference.obj").write_bytes(leaf.compile_unit(HERE / "reference.cpp"))
        vc = leaf.MAIN_REPO_ROOT / "tools/msvc8"
        subprocess.run(["wine", str(vc / "Bin/link.exe"), "/nologo", "/dll",
                        "/libpath:" + leaf.winpath(vc / "Lib"), "/out:reference.dll",
                        "reference.obj", "raster.obj", "kernel32.lib"], cwd=args.dll, check=True)


if __name__ == "__main__":
    main()
