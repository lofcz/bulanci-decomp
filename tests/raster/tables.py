"""Verify the five i386 data arrays and optionally link that same object for the live test."""

import argparse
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
from verify_engine_data_raster import MODES, verify_tables


def verify(data):
    rows, _ = verify_tables(parse(data))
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
                init=address("?InitAlphaBlendLut@CDSApp@@"), lut=symbols["?alphaBlendTable@CDSRasterBlit@@3PAFA"] - base,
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
