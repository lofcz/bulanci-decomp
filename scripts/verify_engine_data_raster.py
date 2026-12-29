"""Replay the source raster grids using retail function ranges and VC8 names."""
import csv
import re
import struct

from eh.coff import parse
from verify_crt import PEReader, address, leaf, require


SOURCE = "src/bulanci/CDSRasterBlit.cpp"
CALLER = "src/bulanci/CDSImage.cpp"
DISPATCH = 0x4368d0

# Table name, callback method, original IDSImage::BlitDispatch load, first destination.
MODES = (
    ("opaque", "Copy", 0x436A89, 3),
    ("keyed", "CopyKeyed", 0x436C02, 4),
    ("opacity", "Blend", 0x436B5E, 4),
    ("mask", "BlendMask", 0x436BAE, 4),
    ("maskOpacity", "BlendMaskOpacity", 0x436B0C, 4),
)


def kernel_ranges():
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
            yield address, end
    if cursor != 0x445740:
        raise ValueError("Incomplete raster code ranges")


def kernel_layout():
    formats = ((method, src, dst) for _, method, _, first in MODES
               for src in range(7) for dst in range(first, 7))
    return zip(formats, kernel_ranges(), strict=True)


def dispatcher_anchors(raw, row):
    """Require the checked dispatcher to name each grid at its own load site."""
    require(row["source"] == CALLER and address(row["va"]) == DISPATCH
            and row["symbol"].startswith("?BlitDispatch@IDSImage@@"), "wrong raster dispatcher")
    _, code = leaf.function(raw, DISPATCH, row["symbol"], row["bindings"])
    require(code == leaf.original(DISPATCH, row["size"]), "unverified raster dispatcher")
    unit = parse(raw)
    section = unit.sections[unit.symbol(row["symbol"]).section]
    return {DISPATCH + rel.offset: (rel.symbol.name, address(row["bindings"][rel.symbol.name]))
            for rel in section.relocations if rel.type == 6 and not rel.addend
            and rel.symbol.storage == 2 and rel.symbol.section == 0
            and "@CDSRasterBlit@@" in rel.symbol.name}


def verify_tables(obj, anchors=None):
    """Return each relocated data grid and its callback names. No code credit."""
    pe = PEReader(leaf.reference_image())
    section, = (s for s in obj.sections.values() if s.name == ".data" and s.size)
    require(section.flags & 0xe0000040 == 0xc0000040 and len(section.data) == 1280
            and len(section.relocations) == 112, "unexpected raster data section")
    if anchors is not None:
        require(len(anchors) == len(MODES), "missing raster dispatcher loads")
    targets = {key: start for key, (start, end) in kernel_layout()}
    require(len(targets) == len(section.relocations), "incomplete raster kernel ranges")
    grids = []
    for i, (name, _, site, _) in enumerate(MODES):
        symbol, = (s for s in section.symbols if s.name.startswith(f"?{name}@CDSRasterBlit@@3"))
        base, = struct.unpack_from("<I", leaf.original(site, 7), 3)
        require(symbol.storage == 2 and symbol.value == 256 * i
                and base == 0x4b08c8 + symbol.value, "incorrect raster offset " + name)
        if anchors is not None:
            require(anchors.get(site + 3) == (symbol.name, base), "wrong raster load " + name)
        grids.append((symbol, base))

    result = bytearray(section.data)
    rows = {}
    for rel in section.relocations:
        sym = rel.symbol
        # VC8 non-type arguments encode zero as A@ and 1..7 as 0..6.
        match = re.fullmatch(r"\?(\w+)@\?\$Blit@\$0(A@|[0-5])\$0([2-5])@CDSRasterBlit@@SA(.+)", sym.name)
        require(match and rel.type == 6 and not rel.addend and not rel.offset % 4
                and rel.offset not in rows, f"invalid raster DIR32 at {rel.offset:#x}")
        body = obj.sections.get(sym.section)
        require(sym.type == 0x20 and sym.storage == 2 and not sym.value and body and body.comdat
                and body.name == ".text" and body.data, "missing raster callback " + sym.name)
        method, x, y, abi = match.groups()
        grid, _ = grids[rel.offset // 256]
        require(grid.name.endswith("3PAP6A" + abi + "A"), "invalid raster callback ABI")
        target = targets.pop((method, 0 if x == "A@" else int(x) + 1, int(y) + 1), None)
        require(target is not None, "unknown or repeated raster callback " + sym.name)
        leaf.relocate(result, 0x4b08c8, rel.offset, rel.type, target)
        rows[rel.offset] = target, sym.name
    require(not targets and result == pe.read(0x4b08c8, 1280), "relocated raster dispatch mismatch")
    return rows, {sym.name: (base, result[sym.value:sym.value + 256],
                             sum(sym.value <= off < sym.value + 256 for off in rows))
                  for sym, base in grids}
