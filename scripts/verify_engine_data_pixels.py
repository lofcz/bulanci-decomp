"""Retail pixel callbacks used by the direct raster tests and VC8 data audit.

Addresses identify entry points only. The match ledger verifies the full
code of each specialization separately from the table relocations.
"""
import struct


PIXEL_CALLBACKS = {
    "00435d00": "??$ReadPacked@$00@PixelOps@@",
    "00435e40": "??$WritePacked@$00@PixelOps@@",
    "00435d30": "??$ReadPacked@$01@PixelOps@@",
    "00435e90": "??$WritePacked@$01@PixelOps@@",
    "00435d70": "??$ReadPacked@$03@PixelOps@@",
    "00435ee0": "??$WritePacked@$03@PixelOps@@",
    "00435db0": "??$ReadBytes@$00@PixelOps@@",
    "00435f30": "??$WriteBytes@$00@PixelOps@@",
    "00435dd0": "??$ReadBytes@$01@PixelOps@@",
    "00435f50": "??$WriteBytes@$01@PixelOps@@",
    "00435df0": "??$ReadBytes@$02@PixelOps@@",
    "00435f80": "??$WriteBytes@$02@PixelOps@@",
    "00435e20": "??$ReadBytes@$03@PixelOps@@",
    "00435fb0": "??$WriteBytes@$03@PixelOps@@",
}


def pixel_bindings(unit):
    """Corroborate every reviewed specialization without reading the data table."""
    import source_index
    from eh.lines import _records, _source, _subsections
    from verify_crt import leaf, require

    path = leaf.ROOT / "src/bulanci/CDSImage.cpp"
    symbols = source_index.symbols(path)
    source = source_index.mask(path.read_text())
    debug = [s for s in unit.sections.values() if s.name == ".debug$S"]
    module, = [s for s in debug if not s.comdat]
    bindings = {}
    files = set()
    for key, prefix in PIXEL_CALLBACKS.items():
        va = int(key, 16)
        abi = "SAIHHHPBX@Z" if prefix.startswith("??$Read") else "SAXHHIHPAX@Z"
        sym = unit.symbol(prefix + abi)
        code = unit.sections[sym.section]
        require(sym.type == 32 and sym.storage == 2 and not sym.value
                and code.name == ".text" and code.comdat and code.size and not code.relocations
                and [s for s in code.symbols if s.type == 32] == [sym], "invalid pixel leaf")
        local, = [s for s in debug if s.selection == 5 and s.associative == sym.section]
        chunks = _subsections(local)
        (proc, record), = _records(chunks)[0x1110]
        (lines, block), = chunks[0xf2]
        refs = [(r.offset, r.type) for r in local.relocations if r.symbol == sym and not r.addend]
        require(all((off, 11) in refs and (off + 4, 10) in refs for off in (proc + 32, lines)),
                "foreign pixel callback record")
        size, file = struct.unpack_from("<II", block, 8)
        require(size == code.size == struct.unpack_from("<I", record, 16)[0],
                "invalid pixel callback extent")
        files.add(file)
        display = record[39:-1].decode("ascii")
        require(symbols.get(va) == sym.name and display == source_index.qualified_name(sym.name)
                and display in source,
                "wrong pixel specialization " + key)
        bindings[sym.name] = va
    require(len(bindings) == 14, "missing pixel callbacks")
    file, = files
    _source(module, file, path)
    return bindings
