"""Verify VC8 SafeSEH registrations independently of handler code and FuncInfo."""

from struct import iter_unpack, unpack_from


def _need(ok, reason):
    if not ok:
        raise ValueError(reason)


def read_handlers(reader):
    """Return preferred VAs from the PE32 load configuration, never code operands."""
    data = reader.data
    (nt,) = unpack_from("<I", data, 60)
    (size,) = unpack_from("<H", data, nt + 20)
    opt = nt + 24
    _need(size >= 96 + 11 * 8, "truncated PE load configuration directory")
    (base,) = unpack_from("<I", data, opt + 28)
    (count,) = unpack_from("<I", data, opt + 92)
    _need(10 < count <= (size - 96) // 8, "missing or truncated PE directory")
    rva, advertised = unpack_from("<II", data, opt + 96 + 10 * 8)
    config = base + rva
    # VC8 advertises the old 64-byte directory. The structure's own Size
    # includes the two additional SafeSEH fields at offsets 64 and 68.
    _need(rva and not config % 4 and advertised >= 64, "invalid load configuration")
    (length,) = unpack_from("<I", reader.read(config, 4))
    _need(length >= 72 and advertised in (64, length), "invalid load configuration size")
    table, entries = unpack_from("<II", reader.read(config, length), 64)
    _need(table and not table % 4 and entries, "invalid SafeSEH table")
    _need(table + 4 * entries <= config or config + length <= table, "SafeSEH overlap")
    handlers = []
    for (offset,) in iter_unpack("<I", reader.read(table, 4 * entries)):
        va = base + offset
        _need(offset and (not handlers or va > handlers[-1]), "unsorted or duplicate SafeSEH RVA")
        reader.read(va, 1, True)
        handlers.append(va)
    return tuple(handlers)


def registered_symbols(coff):
    """Read the COFF symbol indices LINK consumes from .sxdata before stripping it."""
    sections = [s for s in coff.sections.values() if s.name == ".sxdata"]
    if not sections:
        return ()
    feature = coff.symbol("@feat.00")
    _need(
        feature.section == -1 and feature.storage == 3 and not feature.type
        and not feature.aux and feature.value & 1,
        "missing SafeSEH feature bit",
    )
    symbols = {}
    for section in sections:
        # VC8 assembler objects can carry a second copy in a separate
        # unaligned .sxdata section. Both refer to the same COFF index.
        _need(
            section.flags in (0x200, 0x300200)
            and section.size == len(section.data) and section.size and not section.size % 4
            and not section.relocations and len(section.symbols) == 1,
            "invalid .sxdata section",
        )
        decl = section.symbols[0]
        _need(
            decl.name == section.name and decl.storage == 3 and not decl.type and not decl.value
            and len(decl.aux) == 1 and unpack_from("<IH", decl.aux[0]) == (section.size, 0),
            "invalid .sxdata declaration",
        )
        seen = set()
        for (index,) in iter_unpack("<I", section.data):
            sym = coff.symbols.get(index)
            _need(sym and index not in seen and sym.type == 32 and not sym.aux,
                  "invalid or duplicate .sxdata symbol")
            seen.add(index)
            if sym.section:
                code = coff.sections.get(sym.section)
                _need(
                    code and code.flags & 0xE0000020 == 0x60000020
                    and sym.storage in (2, 3) and sym.value < len(code.data),
                    "invalid SafeSEH function",
                )
            else:
                _need(sym.storage == 2 and not sym.value, "invalid SafeSEH external")
            symbols[index] = sym
    return tuple(symbols.values())


def checked_handler(coff, sym, reader, va):
    """Require the parent's local handler in both tables. Neither supplies a binding."""
    _need(
        sym.name.startswith("__ehhandler$") and sym.storage == 3 and sym.section > 0
        and sym in registered_symbols(coff),
        "unregistered COFF handler",
    )
    _need(va in read_handlers(reader), "handler absent from PE SafeSEH table")
