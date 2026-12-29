"""Pair SafeSEH registrations by owner in the retail and linked VC8 images.

The two address sets need not have the same order. No handler or parent
earns code credit here.
"""

from pathlib import Path, PureWindowsPath
from struct import pack

from eh import handlers
from eh.coff import parse
from eh.funcinfo import PEReader
from eh.lines import marker_address
import image_ranges
from linked_data import origin
import match_leaf as leaf
import verify_crt
from verify_eh import engine_rows, need, number, owner_symbol, sites


PREFIX = "__ehhandler$"


def _prologue(pe, obj, name, va, target, chkstk):
    """Replay through the handler push, using the installer selected by LINK."""
    parent = owner_symbol(obj, name)
    primary = obj.sections.get(parent.section)
    handler = obj.symbol(PREFIX + name)
    code = obj.sections.get(handler.section)
    need(primary and primary.name == ".text" and parent.type == 32 and not parent.value
         and code and code.name == ".text$x" and code.associative == primary.index
         and handler.storage == 3 and handler in handlers.registered_symbols(obj),
         "Missing COFF registration for " + name)
    refs = list(sites(primary))
    install, = [r for r in refs if r.symbol.name.startswith(PREFIX)]
    off = install.offset
    need(install.symbol == handler and install.type == 6 and not install.addend
         and off >= 3 and primary.data[off - 3:off] == b"\x6a\xff\x68",
         "Invalid COFF handler push for " + name)
    prefix = bytearray(primary.data[:off + 4])
    for r in refs[:refs.index(install)]:
        need(r.symbol.name == "__chkstk" and chkstk and r.type == 20 and not r.addend,
             "Unexpected prologue relocation for " + name)
        leaf.relocate(prefix, va, r.offset, r.type, chkstk)
    leaf.relocate(prefix, va, off, install.type, target)
    need(pe.read(va, len(prefix), True) == prefix, f"Wrong handler prologue for {name} at {va:#x}")


def _image_parents(reference, listed, rows, objects):
    """Supply retail frames only for image owners missing from the checked ledger."""
    ranges = image_ranges.reviewed()
    for start, end, va in image_ranges.HANDLERS:
        stop, unit, method = ranges[va]
        obj = objects[unit + ".obj"]
        prefix = PREFIX + "?" + "@".join(reversed(method.split("::"))) + "@@"
        symbol, = [s for s in handlers.registered_symbols(obj) if s.name.startswith(prefix)]
        name = symbol.name[len(PREFIX):]
        target, = [a for a in listed if start <= a < end]
        if va in rows:
            row = rows[va]
            need(number(row["va"]) == va and row["source"] == f"src/bulanci/{unit}.cpp"
                 and row["symbol"] == name and va + row["size"] == stop
                 and row["bindings"].get(symbol.name) == target,
                 "Wrong submitted image handler for " + name)
            continue
        # JPEG has checked direct callers. BMP is a virtual override with
        # source-line records for the whole definition.
        callers = {r["bindings"][name] for r in rows.values() if name in r["bindings"]}
        if not callers:
            callers.add(marker_address(obj, f"src/bulanci/{unit}.cpp", name))
        need(callers == {va}, "Wrong image parent " + name)
        # push ebp / lea ebp,[esp-frame] / sub esp,frame / push -1 / push handler
        raw = reference.read(va, 21, True)
        width = 1 if raw.startswith(b"\x55\x8d\x6c\x24") else 4
        frame = -int.from_bytes(raw[4:4 + width], "little", signed=True)
        sub = b"\x83\xec" if width == 1 else b"\x81\xec"
        need(raw[:4] in (b"\x55\x8d\x6c\x24", b"\x55\x8d\xac\x24") and frame > 0
             and raw[4 + width:].startswith(sub + frame.to_bytes(width, "little")
                                           + b"\x6a\xff\x68" + pack("<I", target)),
             "Wrong retail image prologue for " + name)
        yield name, target


def _crt(reference, listed, pe, scoped):
    """Use the verified archive to identify interior labels and external installations."""
    records = verify_crt.load_records()
    runtime = handlers._archive(reference, records, (), listed)
    archive = verify_crt.archive_members(verify_crt.LIBRARY.read_bytes())
    members = {r["member"] for r in records
               if any(verify_crt.address(r["va"]) <= a < verify_crt.address(r["va"]) + r["size"]
                      for a in runtime)
               or any(verify_crt.address(v) in runtime for v in r["bindings"].values())}
    units = {m: parse(archive[m]) for m in members}
    targets = {}
    code = []
    for row in records:
        member = row["member"]
        if member not in units:
            continue
        section = units[member].sections[row["section"]]
        if not section.flags & 0x20:
            continue
        symbols = scoped[PureWindowsPath(member).name]
        base = verify_crt.address(row["va"])
        code.append((section, symbols, base))
        for sym in section.symbols:
            if sym.type != 32 or base + sym.value not in runtime:
                continue
            linked = symbols.get(sym.name)
            need(linked and sym.name not in targets, "Missing or duplicate CRT handler " + sym.name)
            targets[sym.name] = PureWindowsPath(member).name, base + sym.value, linked

    installed = set()
    for section, symbols, base in code:
        for ref in section.relocations:
            name = ref.symbol.name
            if name not in targets or ref.type != 6 or ref.addend:
                continue
            _, original, linked = targets[name]
            start = origin(section, symbols)
            # Include the push or mov opcode and any ModRM/displacement,
            # so a stray pointer in place of the installation cannot pass.
            site = max(0, ref.offset - 3)
            before = section.data[site:ref.offset]
            need(start and reference.read(base + site, len(before) + 4, True) == before + pack("<I", original)
                 and pe.read(start + site, len(before) + 4, True) == before + pack("<I", linked),
                 "Wrong CRT handler installation for " + name)
            installed.add(name)
    need(installed == targets.keys() and {a for _, a, _ in targets.values()} == runtime,
         "Incomplete CRT handler installations")
    return {(unit, name): (a, b) for name, (unit, a, b) in targets.items()}


def _registrations(pairs, original, linked):
    for side, addresses, listed in (("retail", {a for a, _ in pairs}, original),
                                    ("linked", {b for _, b in pairs}, linked)):
        need(len(addresses) == len(pairs), f"Merged {side} SafeSEH handlers")
        need(addresses == listed, f"Missing or unexpected {side} SafeSEH registration")
    return len(pairs)


def verify(pe, objects, scoped, rows):
    """Require one registered linked address per independently identified retail handler."""
    reference = PEReader(leaf.reference_image())
    original = set(handlers.read_handlers(reference))
    linked = set(handlers.read_handlers(pe))
    rows = engine_rows(rows)
    parents = dict(_image_parents(reference, original, rows, objects))
    for va, row in rows.items():
        name, bindings = row["symbol"], row["bindings"]
        if PREFIX + name not in bindings:
            continue
        obj = objects[Path(row["source"]).with_suffix(".obj").name]
        need(name not in parents, "Duplicate retail handler for " + name)
        parents[name] = bindings[PREFIX + name]
        _prologue(reference, obj, name, va, parents[name], bindings.get("__chkstk"))

    runtime = _crt(reference, original, pe, scoped)
    pairs = list(runtime.values())
    selected = []
    for unit, symbols in scoped.items():
        for symbol, address in symbols.items():
            # The CRT and libmad both have a frame.obj.
            if not symbol.startswith(PREFIX) or (unit, symbol) in runtime:
                continue
            name = symbol[len(PREFIX):]
            need(name in parents, "Unexpected linked handler " + symbol)
            pairs.append((parents.pop(name), address))
            selected.append((unit, name, address))
    need(not parents, "Missing linked handlers " + ", ".join(sorted(parents)))
    count = _registrations(pairs, original, linked)

    # LINK may retain a different inline copy from the submitted object.
    # Its local .sxdata and associated prologue must both survive together.
    chkstk = scoped.get("chkstk.obj", {}).get("__chkstk")
    for unit, name, address in selected:
        need(unit in objects and name in scoped[unit], f"Missing linked {name} in {unit}")
        _prologue(pe, objects[unit], name, scoped[unit][name], address, chkstk)
    return count
