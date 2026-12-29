"""Verify VC8 SafeSEH registrations independently of handler code and FuncInfo."""

import hashlib
from collections import defaultdict
from struct import iter_unpack, pack, unpack_from

import match_leaf as leaf
import verify_crt
from eh.coff import parse


def _need(ok, reason):
    if not ok:
        raise ValueError(reason)


def _load_config(reader):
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
    return base, config, table, entries


def read_handlers(reader):
    """Return preferred VAs from the PE32 load configuration, never code operands."""
    base, _, table, entries = _load_config(reader)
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


def _archive(reader, records, reserved, listed):
    """Resolve local, interior and external registrations from exact VC8 members."""
    wanted = {
        "__load_config_used", "__SEH_prolog4", "__except_handler4", "__local_unwind4",
        "__global_unwind2", "___CxxFrameHandler3", "___InternalCxxFrameHandler",
    }
    members = {r["member"] for r in records if r["symbol"] in wanted}
    selected = [r for r in records if r["member"] in members]
    _need(wanted <= {r["symbol"] for r in selected}, "missing SafeSEH archive evidence")
    report = verify_crt.verify_all(records=selected, reserved=reserved)
    _need(not report["summary"]["excluded"], "overlapping SafeSEH archive evidence")
    config, = [r for r in selected if r["symbol"] == "__load_config_used"]
    _, va, table, count = _load_config(reader)
    _need(
        va == verify_crt.address(config["va"]) and config["size"] == 72
        and table == verify_crt.address(config["bindings"]["___safe_se_handler_table"])
        and count == verify_crt.address(config["bindings"]["___safe_se_handler_count"]),
        "wrong SafeSEH load configuration",
    )
    expected = archive_registrations(selected)
    actual = {
        addr for addr in listed for s in report["sections"]
        if s["kind"] == "code" and s["va"] <= addr < s["va"] + s["size"]
    }
    _need(actual == expected, "inconsistent CRT SafeSEH registration")
    return expected


def archive_registrations(records):
    """Resolve the selected members' .sxdata symbols using only the link layout."""
    raw = verify_crt.LIBRARY.read_bytes()
    _need(hashlib.sha256(raw).hexdigest() == verify_crt.LIBRARY_SHA256, "unexpected libcmt.lib")
    archive = verify_crt.archive_members(raw)
    objects = {m: parse(archive[m]) for m in {r["member"] for r in records}}
    bases = {(r["member"], r["section"]): verify_crt.address(r["va"]) for r in records}

    # __except_handler4 is registered by a consumer and defined in another
    # member. The assembly prologue's DIR32 uses an untyped external.
    public = defaultdict(list)
    installed = set()
    for member, index in bases:
        sec = objects[member].sections[index]
        if not sec.flags & 0x20:
            continue
        for sym in sec.symbols:
            if sym.storage == 2 and sym.type == 32 and not sym.aux and sym.value < sec.size:
                public[sym.name].append((member, sym))
        for ref in sec.relocations:
            if ref.type != 6 or ref.addend:
                continue
            sym = ref.symbol
            if sym.section:
                installed.add((member, sym.index))
            elif sym.storage == 2 and sym.type in (0, 32) and not sym.value and not sym.aux:
                installed.add(sym.name)
    expected = {}
    for member, obj in objects.items():
        for sym in registered_symbols(obj):
            owner, definition = member, sym
            if not sym.section:
                (owner, definition), = public[sym.name]
            key = (member, sym.index) if sym.section else sym.name
            _need(
                obj.symbol(sym.name) == sym and key in installed
                and (owner, definition.section) in bases,
                "missing CRT handler evidence",
            )
            addr = bases[owner, definition.section] + definition.value
            identity = owner, definition.index
            _need(expected.setdefault(addr, identity) == identity, "ambiguous CRT handler")
    return set(expected)


def audit(reader, report, rows):
    """Reconstruct LINK's RVA table from post-overlap verify_eh results. No byte credit."""
    _need(reader.data == leaf.reference_image(), "SafeSEH audit requires the verified image")
    records = verify_crt.load_records()
    reserved = [*report["sections"], *rows.values()]
    base, _, table, count = _load_config(reader)
    listed = set(read_handlers(reader))
    runtime = _archive(reader, records, reserved, listed)
    active = {(s["kind"], s["va"], s["size"]) for s in report["sections"]}
    proved = set(runtime)
    for result in (*report["rows"].values(), *report["associated"].values()):
        if result["status"] != "exact":
            continue
        code, data = result["sections"]
        va = result["handler"]
        info = result["funcinfo"]
        _need(
            (code["kind"], data["kind"]) == (".text$x", ".xdata$x")
            and code["va"] <= va < code["va"] + code["size"]
            and data["va"] <= info <= data["va"] + data["size"] - 36
            and va not in proved and va in listed,
            "invalid engine SafeSEH entry",
        )
        for node in code, data:
            key = node["kind"], node["va"], node["size"]
            _need(node["verified"] and key in active, "unverified or duplicate EH section")
            active.remove(key)
        proved.add(va)
    for section in (*reserved, *records):
        start = verify_crt.address(section["va"])
        _need(
            start + section["size"] <= table or table + count * 4 <= start,
            "overlapping SafeSEH table",
        )
    rebuilt = b"".join(pack("<I", va - base) for va in sorted(proved))
    return {
        "safe_seh_count": count,
        "safe_seh_crt": len(runtime),
        "safe_seh_engine": len(proved) - len(runtime),
        "safe_seh_missing": sorted(listed - proved),
        "safe_seh_complete": len(proved) == count and rebuilt == reader.read(table, count * 4),
    }
