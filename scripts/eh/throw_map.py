"""Verify VC8 throw metadata COMDATs against the pinned x86 image."""
import re
import struct
from collections import Counter
from functools import lru_cache

from eh.coff import parse
from match_leaf import reference_image


def require(ok, message):
    if not ok:
        raise ValueError(message)


def word(data, offset=0):
    return struct.unpack_from("<I", data, offset)[0]


@lru_cache(maxsize=1)
def regions():
    pe = reference_image()
    header = word(pe, 60)
    count, opt = struct.unpack_from("<H12xH", pe, header + 6)
    base = word(pe, header + 52)
    result = {}
    for i in range(count):
        pos = header + 24 + opt + i * 40
        name, size, rva, raw, ptr = struct.unpack_from("<8sIIII", pe, pos)
        name = name.rstrip(b"\0")
        if name in (b".data", b".rdata", b".text"):
            result[name] = base + rva, pe[ptr:ptr + min(size, raw)]
    return result


def read(va, size, section=b".rdata"):
    base, data = regions()[section]
    start = va - base
    require(0 <= start and start + size <= len(data), f"outside {section!r}: {va:#x}")
    return data[start:start + size]


@lru_cache(maxsize=1)
def type_info_vtable():
    base, data = regions()[b".data"]
    token = b".?AVtype_info@@\0"
    require(data.count(token) == 1, "ambiguous type_info name")
    descriptor = base + data.index(token) - 8
    vfptr, spare = struct.unpack("<II", read(descriptor, 8, b".data"))
    require(not spare and not vfptr % 4, "bad type_info descriptor")
    locator, first = struct.unpack("<II", read(vfptr - 4, 8))
    read(first, 1, b".text")  # address range only
    sig, offset, cd, td, hierarchy = struct.unpack("<5I", read(locator, 20))
    require((sig, offset, cd, td) == (0, 0, 0, descriptor), "invalid type_info locator")
    sig, flags, count, array = struct.unpack("<4I", read(hierarchy, 16))
    require((sig, flags, count) == (0, 0, 1), "invalid type_info hierarchy")
    bcd = word(read(array, 4))
    fields = struct.unpack("<7I", read(bcd, 28))
    require(fields == (descriptor, 0, 0, 0xffffffff, 0, 64, hierarchy),
            "type_info base descriptor mismatch")
    return vfptr


def _coff(obj):
    """Only whole, singly named throw metadata COMDATs are eligible."""
    coff = parse(obj)
    counts = Counter(sym.name for sym in coff.symbols.values())
    definitions = {}
    for sym in coff.symbols.values():
        name = sym.name
        if not sym.section or not name.startswith(("__TI", "__CT", "??_R0")):
            continue
        require(sym.section > 0 and sym.storage == 2 and not sym.type and not sym.value
                and counts[name] == 1, f"invalid COFF definition {name}")
        sec = coff.sections[sym.section]
        # VC8 puts writable TypeDescriptors in .data and read-only throw records in .xdata$x.
        expected, flags = ((".data", 0xC0000040) if name.startswith("??_R0")
                           else (".xdata$x", 0x40000040))
        require(sec.name == expected and sec.comdat and sec.selection == 2
                and sec.flags & 0xE00000E0 == flags
                and len(sec.data) == sec.size > 0, f"bad metadata section {sec.index}")
        require(len(sec.symbols) == 2 and any(s.name == sec.name and s.storage == 3
                and s.aux for s in sec.symbols), f"ambiguous section {sec.index}")
        refs = {}
        for rel in sec.relocations:
            target = rel.symbol
            require(rel.type == 6 and not rel.offset % 4 and rel.offset not in refs
                    and not rel.addend and target.storage == 2 and counts[target.name] == 1,
                    f"invalid DIR32 in {name}")
            if target.name == "??_7type_info@@6B@":
                require(not target.section and not target.value and not target.type,
                        "expected external type_info vftable")
            if ((name.startswith("__TI") and rel.offset in (4, 8)) or
                    (name.startswith("__CT??_R0") and rel.offset == 24)):
                require(target.type == 0x20 and target.section >= 0 and not target.value,
                        "expected throw metadata function")
            refs[rel.offset] = target.name
        definitions[name] = sec.index, sec.data, refs
    return definitions


def locate_catch(obj, name):
    """Resolve a VC8 class-pointer descriptor without using a handler address."""
    require(re.fullmatch(r"\?\?_R0PAV[A-Za-z_][A-Za-z0-9_]*@@@8", name),
            "unsupported catch type")
    definitions = _coff(obj)
    require(name in definitions, "missing catch descriptor")
    _, raw, refs = definitions[name]
    require(refs == {0: "??_7type_info@@6B@"} and
            raw == bytes(8) + b"." + name[5:-2].encode("ascii") + b"\0",
            "invalid catch descriptor")
    base, data = regions()[b".data"]
    token = struct.pack("<I", type_info_vtable()) + raw[4:]
    start = data.find(token)
    require(start >= 0 and not (base + start) % 4 and data.find(token, start + 1) < 0,
            "missing or ambiguous catch descriptor")
    return base + start


def verify_throw(obj, symbol, va, bindings):
    """Return one row per verified section. Invalid graphs raise ValueError."""
    return _verify(_coff(obj), symbol, va, bindings)


def locate_throw(obj, symbol, bindings):
    """Find a unique PE graph by following data references backwards, never code."""
    meta = _coff(obj)
    if symbol not in meta or not symbol.startswith("__TI"):
        raise ValueError("unknown throw root")
    try:
        array = meta[symbol][2][12]
        first = meta[array][2][4]
        descriptor = meta[first][2][4]
        raw = meta[descriptor][1]
    except KeyError as exc:
        raise ValueError("incomplete throw metadata") from exc

    def find(section, token):
        base, data = regions()[section]
        offset = data.find(token)
        while offset >= 0:
            if not offset % 4:
                yield base + offset
            offset = data.find(token, offset + 1)

    def parents(children, field):
        for address in children:
            for site in find(b".rdata", struct.pack("<I", address)):
                yield site - field

    descriptors = find(b".data", struct.pack("<I", type_info_vtable()) + raw[4:])
    roots = parents(parents(parents(descriptors, 4), 4), 12)
    graphs = []
    externals = {name: address for name, address in bindings.items() if name not in meta}
    for candidate in roots:
        try:
            graphs.append(_verify(meta, symbol, candidate, externals))
        except ValueError:
            continue
    require(len(graphs) == 1, f"expected one independent candidate, got {len(graphs)}")
    return _verify(meta, symbol, graphs[0][0]["va"], bindings)


def _verify(definitions, symbol, va, bindings):
    root = re.fullmatch(r"__TI([1-9][0-9]*)(.+)", symbol)
    require(root is not None, "expected __TI throw-info symbol")
    expected_count = int(root.group(1))
    rows = {}
    resolved = {k: int(v, 0) if isinstance(v, str) else v for k, v in bindings.items()}
    vf = "??_7type_info@@6B@"
    require(resolved.setdefault(vf, type_info_vtable()) == type_info_vtable(), "RTTI binding mismatch")

    def visit(name, address, kind):
        require(address % 4 == 0 and resolved.setdefault(name, address) == address,
                f"conflicting address for {name}")
        require(name in definitions, f"missing throw metadata {name}")
        section, raw, refs = definitions[name]
        n = len(raw)
        pe = read(address, n, b".data" if kind == "TypeDescriptor" else b".rdata")
        if section in rows:
            require(rows[section]["symbol"] == name, "aliased COFF definition")
            return
        children = {}
        optional = set()
        if kind == "ThrowInfo":
            require(n == 16 and refs.get(12) == "__CTA" + symbol[4:], "bad ThrowInfo")
            children[12] = "CatchableTypeArray"
            optional = {4, 8}
        elif kind == "CatchableTypeArray":
            require(n == 4 + expected_count * 4 and word(raw) == expected_count,
                    "bad catchable count")
            children = {offset: "CatchableType" for offset in range(4, n, 4)}
            require(refs.get(4, "").startswith("__CT??_R0" + root.group(2) + "@8"),
                    "first catchable type differs from throw type")
        elif kind == "CatchableType":
            # VC8 appends the copy constructor (when present) and decimal
            # sizeOrOffset to the decorated TypeDescriptor name.
            require(n == 28 and refs.get(4, "").startswith("??_R0") and
                    name == "__CT" + refs[4] + refs.get(24, "") + str(word(raw, 20)),
                    "bad CatchableType")
            children[4] = "TypeDescriptor"
            optional = {24}
        else:
            require(name.endswith("@8") and refs == {0: vf} and raw[4:] ==
                    b"\0\0\0\0." + name[5:-2].encode("ascii") + b"\0", "bad TypeDescriptor")
            optional = {0}
        require(set(children) <= refs.keys() <= set(children) | optional, f"unexpected refs in {name}")
        for offset in optional - refs.keys():
            require(word(raw, offset) == 0, "missing external relocation")
        fixed = bytearray(raw)
        for site, target in refs.items():
            if site in children:
                child = word(pe, site)
                visit(target, child, children[site])
            else:
                require(target in resolved, f"missing external binding {target}")
                if target != vf:
                    read(resolved[target], 1, b".text")
            struct.pack_into("<I", fixed, site, resolved[target])
        require(fixed == pe, f"data mismatch for {name} at {address:#x}")
        for prior in rows.values():
            require(address + n <= prior["va"] or prior["va"] + prior["size"] <= address,
                    "overlapping distinct throw sections")
        rows[section] = {"section": section, "va": address, "size": n, "verified": True,
                             "symbol": name, "kind": kind}

    require(isinstance(va, int), "invalid throw address")
    visit(symbol, va, "ThrowInfo")
    return list(reversed(rows.values()))
