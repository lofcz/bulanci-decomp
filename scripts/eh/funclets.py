"""Find independently anchored VC8 unwind sections for unsubmitted functions.

An exact caller or the source marker enclosing a virtual's C13 line records
supplies the primary VA. The PE unwind map and COFF funclet offsets supply
possible SafeSEH addresses. Neither the primary nor a slot earns coverage.
"""

from collections import defaultdict
import struct

import check_matches
import match_leaf as leaf
import verify_eh as eh
from eh.handlers import checked_handler, read_handlers
from eh.lines import marker_address
from eh.vtables import extract


def _caller_address(name, source, callers, objects):
    addresses = set()
    for row in callers:
        obj = objects[row["source"]]
        target = eh.parsed(obj).symbol(name)
        refs = [r for r in eh.verified_parent(obj, row) if r.symbol == target]
        eh.need(
            target.type == 32 and target.storage == 2 and not target.value and not target.aux
            and (target.section > 0 if row["source"] == source else target.section == 0)
            and refs and all(r.type == 20 and not r.addend for r in refs),
            "missing direct caller",
        )
        addresses.add(eh.number(row["bindings"][name]))
    eh.need(len(addresses) == 1, "conflicting caller addresses")
    return addresses.pop()


def _routes(coff, primary, handler, name, infos):
    """Only direct unwind actions can witness the code base without a parent body."""
    info = coff.symbol("__ehfuncinfo$" + name)
    data = coff.sections[info.section]
    code = coff.sections[handler.section]
    eh.need(
        data.name == ".xdata$x" and code.name == ".text$x"
        and data.associative == code.associative == primary.index,
        "unrelated EH sections",
    )
    actions = {}
    for ref in eh.sites(data):
        symbol = ref.symbol
        if symbol.name.startswith("__unwindfunclet$"):
            eh.need(
                ref.type == 6 and not ref.addend and symbol.section == code.index
                and symbol.name.startswith("__unwindfunclet$" + name + "$")
                and symbol.value < handler.value,
                "foreign unwind action",
            )
            actions[ref.offset] = symbol.value
    eh.need(actions, "no unwind actions")
    for fi in infos:
        if fi["tryMap"] or fi["maxState"] * 8 + 36 != data.size:
            continue
        base = fi["va"] - info.value
        targets = {u["va"] + 4 - base: u["action"] for u in fi["unwindMap"] if u["action"]}
        if targets.keys() != actions.keys():
            continue
        starts = {targets[offset] - value for offset, value in actions.items()}
        if len(starts) == 1:
            yield starts.pop() + handler.value


def _virtual_class(name):
    method, _, signature = name.partition("@@")
    if name.startswith("?") and not name.startswith("??") and signature.startswith(("UAE", "UBE")):
        return method.partition("@")[2]
    return ""


def _virtual_address(coff, source, name, rows, units):
    """Confirm the override against its interface entirely within COFF."""
    cls = _virtual_class(name)
    prefix = "??_7" + cls + "@@6B"
    host = coff
    tables = {table.name: table for table in extract(coff)}
    groups = [tables]
    if not any(key.startswith(prefix) for key in tables):
        # A separately compiled override needs a unique constructor unit
        # that installs the table and declares this exact external method.
        ctors = [r for r in rows.values() if r["symbol"].startswith("??0" + cls + "@@")]
        unit, = {r["source"] for r in ctors}
        host = eh.parsed(units[unit])
        tables = {table.name: table for table in extract(host)}
        groups.append(tables)
    owner = host.symbol(name)
    (table, slot), = [
        (table, slot) for table in tables.values() if table.name.startswith(prefix)
        for slot in table.slots if slot.symbol_index == owner.index and not slot.fallback
    ]
    if host is not coff:
        eh.need(
            not owner.section and not owner.value and not owner.aux
            and owner.storage == 2 and owner.type == 32
            and any(ref.type == 6 and not ref.addend and ref.symbol == host.symbol(table.name)
                    for row in ctors for ref in eh.verified_parent(units[unit], row)),
            "missing constructor installation of external override",
        )
    interface = table.name[len(prefix):-1]
    eh.need(table.object_offset and interface.endswith("@@"), "expected secondary interface")
    expected = name.partition("@")[0] + "@" + interface + name.partition("@@")[2]
    for group in groups:
        base = group["??_7" + interface + "6B@"]
        inherited, = [s for s in base.slots if s.offset == slot.offset]
        eh.need(
            not base.object_offset and not inherited.fallback and inherited.target == expected,
            "interface method mismatch",
        )
    return marker_address(coff, source, name), host


def _calls(coff, source, refs, rows, trusted, host):
    """A marker alone needs corroboration through allocation and the following calls."""
    virtual = host is not None
    if virtual:
        eh.need(refs[0].symbol.name == "??2@YAPAXI@Z", "expected operator new")
    callees = set()
    calls = []
    for index, ref in enumerate(refs):
        if ref.type != 20:
            # A corrupted call must not silently shorten the compared prefix.
            target = ref.symbol
            eh.need(
                ref.type == 6 and target.storage == 2 and not target.type
                and not target.aux and coff.symbol(target.name) == target,
                "invalid data reference after calls",
            )
            section = coff.sections.get(target.section)
            if not target.section and virtual and host is not coff:
                # VC8 loads the second word of a point before its first.
                # Require the direct base reference as well as that interior
                # reference and resolve both in the constructor unit only.
                base = refs[index + 1]
                eh.need(not target.value and ref.addend == 4 and base.type == 6
                        and not base.addend and base.symbol == target,
                        "missing paired external data reference")
                target = host.symbol(target.name)
                eh.need(target.storage == 2 and not target.type and not target.aux,
                        "invalid external data definition")
                section = host.sections.get(target.section)
            else:
                eh.need(not ref.addend, "indirect data reference")
            eh.need(
                section and section.flags & 0xE0000040 == 0x40000040
                and target.value + ref.addend + 4 <= len(section.data),
                "expected direct read-only data after calls",
            )
            break
        callee = ref.symbol
        eh.need(
            not ref.addend and callee.storage == 2 and callee.type == 32
            and callee.section >= 0 and not callee.value and not callee.aux
            and coff.symbol(callee.name) == callee,
            "invalid call relocation",
        )
        address = eh.number(trusted[callee.name])
        if virtual and not calls:
            eh.need(callee.section == 0, "local operator new")
        else:
            row = rows[address]
            eh.need(
                row["symbol"] == callee.name
                and (callee.section > 0) == (row["source"] == source),
                "invalid callee definition",
            )
            if callee.section:
                section = coff.sections[callee.section]
                eh.need(
                    section.name == ".text" and section.selection in (1, 2)
                    and section.flags & 0xE0000020 == 0x60000020,
                    "invalid local callee section",
                )
            callees.add(address)
        calls.append(ref)
        if not virtual:
            break
    else:
        # A marker-only witness must reach an explicit data reference.
        # Truncating both COFF relocation counts can otherwise drop calls.
        raise ValueError("unterminated virtual call sequence")
    eh.need(len(callees) >= (2 if virtual else 1), "insufficient verified calls")
    return calls


def _anchor(coff, source, name, va, rows, trusted, reader, infos, registered, host):
    owner = coff.symbol(name)
    primary = coff.sections[owner.section]
    eh.need(
        owner.type == 32 and owner.storage == 2 and not owner.value and not owner.aux
        and primary.name == ".text" and primary.selection == 1
        and primary.flags & 0xE0000020 == 0x60000020
        and [s for s in primary.symbols if s.type == 32] == [owner],
        "expected one external function without inline catches",
    )
    eh.need(
        all(start + row["size"] <= va or va + primary.size <= start
            for start, row in rows.items()),
        "overlapping primary",
    )
    handler = coff.symbol("__ehhandler$" + name)
    refs = list(eh.sites(primary))
    eh.need(
        refs and refs[0].symbol == handler and refs[0].type == 6 and not refs[0].addend
        and sum(r.symbol.name.startswith("__ehhandler$") for r in refs) == 1,
        "expected one handler reference",
    )
    cookie = coff.symbol("___security_cookie")
    eh.need(
        cookie.storage == 2 and not cookie.type and not cookie.value
        and not cookie.section and not cookie.aux,
        "invalid security cookie",
    )
    index = 1
    while index < len(refs) and refs[index].symbol == cookie:
        eh.need(refs[index].type == 6 and not refs[index].addend, "invalid cookie reference")
        index += 1
    eh.need(index in (2, 3) and index < len(refs), "incomplete prologue")
    calls = _calls(coff, source, refs[index:], rows, trusted, host)
    header = bytearray(primary.data[:calls[-1].offset + 4])
    for ref in refs[1:index] + calls:
        leaf.relocate(header, va, ref.offset, ref.type, eh.number(trusted[ref.symbol.name]))
    original = reader.read(va, len(header), True)
    matches = []
    for address in registered.intersection(_routes(coff, primary, handler, name, infos)):
        fixed = header.copy()
        leaf.relocate(fixed, va, refs[0].offset, 6, address)
        if fixed == original:
            matches.append(address)
    eh.need(len(matches) == 1, "no unique prologue match")
    checked_handler(coff, handler, reader, matches[0])
    return matches[0]


def candidates(rows, objects, trusted):
    """Yield (source, symbol, VA, handler VA) for subsequent full EH-pair proof.

    Only use the replayed engine rows, their full units and verified bindings.
    Never export these candidates as function bindings or as matched rows.
    """
    callers = defaultdict(list)
    accepted = {r["symbol"] for r in rows.values()} | trusted.keys()
    for row in rows.values():
        for name in row["bindings"]:
            if name.startswith("?") and name not in accepted and "@?A0x" not in name:
                callers[name].append(row)
    definitions = defaultdict(list)
    handlers = set()
    direct = set()
    allow_virtual = "??2@YAPAXI@Z" in trusted
    units = {}
    for source in sorted({r["source"] for r in rows.values()}):
        obj = units[source] = objects(source) if callable(objects) else objects[source]
        coff = eh.parsed(obj)
        for sym in coff.symbols.values():
            if (sym.section > 0 and sym.name not in accepted and "@?A0x" not in sym.name
                    and (sym.name in callers or (allow_virtual and _virtual_class(sym.name)))):
                definitions[sym.name].append(source)
            if sym.name.startswith("__ehhandler$"):
                handlers.add(sym.name.removeprefix("__ehhandler$"))
        for sec in coff.sections.values():
            if sec.flags & 0x20:
                direct.update(r.symbol.name for r in sec.relocations if r.type == 20)

    reader, infos = eh.image()
    registered = set(read_handlers(reader))
    for name in sorted(handlers & definitions.keys()):
        virtual = name not in callers
        if len(definitions[name]) != 1 or (virtual and name in direct):
            continue
        source = definitions[name][0]
        try:
            coff = eh.parsed(units[source])
            host = None
            if virtual:
                va, host = _virtual_address(coff, source, name, rows, units)
            else:
                va = _caller_address(name, source, callers[name], units)
            bodies = check_matches.source_bodies(leaf.ROOT / source).get(va, ())
            if len(bodies) != 1 or check_matches.FORBIDDEN.search(bodies[0]):
                continue
            address = _anchor(coff, source, name, va, rows, trusted, reader, infos, registered, host)
        except (ValueError, KeyError, IndexError, struct.error):
            continue
        yield source, name, va, address
