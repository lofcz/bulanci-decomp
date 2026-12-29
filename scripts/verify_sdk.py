"""Replay the VC8 import directory, linker thunks and DirectX data.

The keyboard object array lives in an executable section but contains data.
The short import member describes linkage only. Count its PE thunk separately.
"""
import argparse
import hashlib
import json
import struct

import match_leaf as leaf
from eh.coff import parse
from eh.funcinfo import PEReader
from verify_crt import address, iter_members, require


SDK = leaf.MAIN_REPO_ROOT / "tools/dxsdk_feb2007/Lib/x86"
PLATFORM = leaf.MAIN_REPO_ROOT / "tools/msvc8/PlatformSDK/Lib"
IMPORTS = leaf.ROOT / "config/bulanci/sdk_imports.jsonl"
HASHES = {
    "Uuid.Lib": "0203c94d6b50b72bab276b367c33e7ff22956304e148c07a6e6e2570f2a6a615",
    "Kernel32.Lib": "42a96eb7aac53303254d4a5e061e94429d436dab353ff37774314c31dee4e6f2",
    "AdvAPI32.Lib": "6c48cbfa0d4c01a86790b869f008c8af08cba4fc6b6d4ec617463e4be14b7acd",
    "User32.Lib": "ad95124a0182d955a0065f5817ee92746f602d0535a1c359a2789c422b830c2a",
    "Gdi32.Lib": "f4406a901fd94faa227058c6366d62a3f8ef26de0f44abe51e456056552643de",
    "Ole32.Lib": "6dc92546f6641c922a9d81a3c7d62cf9bc6ca97a9855c141199e53459ff159ef",
    "ddraw.lib": "171fc10b66fa936a5a4cbccd3310085b543d1581401d3b7a1785f3e0374f4f01",
    "dxguid.lib": "aac4a22574ca63a78cb69df6ba9b6c18da1a7c3212eb417d49bd7bf56be89448",
    "dinput.lib": "1610f36adfa944b5716020ea501aa23d0de7209e3627a6e0115de183958fb3f2",
    "WinMM.Lib": "7964d85ac35ba37829058093927ba0f22c08b5d506c512b552c54bc1a2db6202",
}
KEYBOARD = r"obj\i386\dilib2.obj"
GUIDS = r"obj\i386\dxguid.obj"
COM_GUIDS = r"obj\i386\cguid_i.obj"
CREATE = "_DirectInputCreateW@16"
TIMER = "_timeGetTime@0"
DIRECTPLAY = (
    ("_DPAID_INet", 0x486cf0),
    ("_DPAID_ServiceProvider", 0x486d00),
    ("_CLSID_DirectPlayLobby", 0x486d10),
    ("_IID_IDirectPlayLobby3A", 0x486d20),
    ("_DPSPGUID_TCPIP", 0x486d30),
    ("_DPSPGUID_IPX", 0x486d40),
    ("_CLSID_DirectPlay", 0x486d50),
    ("_IID_IDirectPlay4A", 0x486d60),
)


def archive(name):
    require(name in HASHES, "unknown SDK archive")
    directory = PLATFORM if name.endswith(".Lib") else SDK
    raw = (directory / name).read_bytes()
    require(hashlib.sha256(raw).hexdigest() == HASHES[name], "unexpected " + name)
    return raw


def library(name):
    return list(iter_members(archive(name)))


def object_member(members, name):
    bodies = [body for key, body in members if key == name]
    require(len(bodies) == 1, "missing or ambiguous SDK member " + name)
    return parse(bodies[0])


def indexed_symbols(raw):
    """Both VC8 linker indexes must name the same member for each symbol."""
    def member(pos):
        require(raw[pos:pos + 16].rstrip() == b"/", "missing SDK linker index")
        size = int(raw[pos + 48:pos + 58])
        start = pos + 60
        return raw[start:start + size], start + size + size % 2

    first, pos = member(8)
    second, _ = member(pos)
    count, = struct.unpack_from(">I", first)
    offsets = struct.unpack_from(f">{count}I", first, 4)
    names = first[4 + 4 * count:].split(b"\0")[:count]
    n, = struct.unpack_from("<I", second)
    members = struct.unpack_from(f"<{n}I", second, 4)
    nsym, = struct.unpack_from("<I", second, 4 + 4 * n)
    ids = struct.unpack_from(f"<{nsym}H", second, 8 + 4 * n)
    labels = second[8 + 4 * n + 2 * nsym:].split(b"\0")[:nsym]
    require(count == nsym and all(1 <= i <= n for i in ids), "invalid SDK index")
    entries = dict(zip(names, offsets))
    require(len(entries) == count and entries == dict(zip(labels, (members[i - 1] for i in ids))),
            "inconsistent SDK linker indexes")
    return entries


def code_import(raw, index, symbol):
    key = symbol.encode("ascii")
    offset = index.get(key)
    require(offset and offset == index.get(b"__imp_" + key), "missing or ambiguous SDK import")
    size = int(raw[offset + 48:offset + 58])
    body = raw[offset + 60:offset + 60 + size]
    sig, tag, version, machine, _, length, hint, flags = struct.unpack_from("<HHHHIIHH", body)
    name, dll, tail = body[20:].split(b"\0", 2)
    require((sig, tag, version, machine, length, flags) == (0, 0xffff, 0, 0x14c, size - 20, 12)
            and not tail and name == key and raw[offset:offset + 16].rstrip(b" /") == dll,
            "invalid SDK code import")
    # IMPORT_OBJECT_NAME_UNDECORATE removes the stdcall prefix and suffix.
    return dll, hint, name[1:].split(b"@")[0]


def verify_imports(pe, layout):
    """Replay name order and one-based per-DLL slot order. Slot zero places the DLL name."""
    header, = struct.unpack_from("<I", pe.data, 60)
    opt = header + 24
    base, = struct.unpack_from("<I", pe.data, opt + 28)
    directory, desc_size = struct.unpack_from("<II", pe.data, opt + 104)
    iat, table_size = struct.unpack_from("<II", pe.data, opt + 192)
    require(all(isinstance(r, dict) and set(r) == {"lib", "slot", "symbol"}
                and isinstance(r["lib"], str) for r in layout), "invalid SDK import row")
    libraries = {r["lib"] for r in layout}
    require(desc_size == 20 * (len(libraries) + 1) and table_size == 4 * len(layout),
            "invalid SDK import layout")
    archives = {lib: archive(lib) for lib in libraries}
    indexes = {lib: indexed_symbols(raw) for lib, raw in archives.items()}
    blocks = bytearray()
    slots = {lib: {} for lib in libraries}
    names = {}
    dlls = {}
    items = {}
    for row in layout:
        lib, slot, symbol = row["lib"], row["slot"], row["symbol"]
        require(type(slot) is int and slot >= 0 and isinstance(symbol, str), "invalid import")
        rva = directory + desc_size + table_size + len(blocks)
        if slot:
            require(slot not in slots[lib] and symbol not in items, "duplicate SDK import")
            dll, hint, name = code_import(archives[lib], indexes[lib], symbol)
            require(dlls.setdefault(lib, dll) == dll, "inconsistent SDK DLL")
            slots[lib][slot] = rva
            items[symbol] = dict(library=lib, member=dll.decode("ascii"),
                                 symbol="__imp_" + symbol, slot=4 * (slot - 1))
            block = struct.pack("<H", hint) + name + b"\0"
        else:
            require(not symbol and lib not in names and lib in dlls, "invalid SDK descriptor")
            names[lib] = rva
            block = dlls[lib] + b"\0"
        blocks.extend(block + bytes(len(block) % 2))

    require(set(names) == libraries, "missing SDK descriptor")
    tables = bytearray()
    offsets = {}
    for lib in sorted(libraries, key=dlls.get):
        offsets[lib] = len(tables)
        for i in range(1, len(slots[lib]) + 1):
            require(i in slots[lib], "missing SDK slot")
            tables.extend(struct.pack("<I", slots[lib][i]))
        tables.extend(bytes(4))
    descriptors = b"".join(struct.pack("<5I", directory + desc_size + offsets[lib],
                                       0, 0, names[lib], iat + offsets[lib])
                           for lib in names) + bytes(20)
    expected = descriptors + tables + blocks
    require(pe.read(base + iat, table_size) == tables, "SDK address table mismatch")
    require(pe.read(base + directory, len(expected)) == expected, "SDK import directory mismatch")
    for item in items.values():
        item["slot"] += base + iat + offsets[item["library"]]
    return items, [dict(va=base + va, size=size, kind="import", symbol=symbol, relocations=0)
                   for va, size, symbol in ((iat, table_size, "Import address table"),
                                            (directory, len(expected), "Import directory"))]


def verify_thunk(pe, imports, va, symbol):
    info = imports[symbol]
    opcode, modrm, slot = struct.unpack("<BBI", pe.read(va, 6, True))
    require(opcode == 0xff and modrm == 0x25, "expected indirect PE32 jump")
    require(slot == info["slot"], "wrong SDK import slot")
    return dict(info, va=va, size=6, kind="thunk", symbol=symbol, relocations=0)


def verify_all(reserved=()):
    pe = PEReader(leaf.reference_image())
    inputs = library("dinput.lib")
    guids = object_member(library("dxguid.lib"), GUIDS)
    com = object_member(library("Uuid.Lib"), COM_GUIDS)
    keyboard = object_member(inputs, KEYBOARD)
    origins = {id(guids): ("dxguid.lib", GUIDS), id(keyboard): ("dinput.lib", KEYBOARD),
               id(com): ("Uuid.Lib", COM_GUIDS)}
    # ResetMembers copies GUID_NULL into both the application and provider IDs.
    # All eight loads must identify the same object, even in a run of zeros.
    null_guid = 0x49efd8
    for base in (0x43aae8, 0x43ab0c):
        for i in range(4):
            op, addr = struct.unpack("<HI", pe.read(base + 9 * i, 6, True))
            require(op == 0x158b and addr == null_guid + 4 * i, "wrong GUID_NULL reference")
    symbols = {}
    verified = []
    for obj, name, va in (
        (guids, "_IID_IDirectSound", 0x486cd0),
        (guids, "_CLSID_DirectSound", 0x486ce0),
        *((guids, symbol, addr) for symbol, addr in DIRECTPLAY),
        (guids, "_GUID_SysKeyboard", 0x486d70),
        (guids, "_GUID_Key", 0x486d80),
        (keyboard, "_c_rgodfDIKeyboard", 0x4557a0),
        (keyboard, "_c_dfDIKeyboard", 0x48af54),
        (com, "_GUID_NULL", null_guid),
    ):
        sym = obj.symbol(name)
        sec = obj.sections[sym.section]
        require(sym.value == 0 and sec.size == len(sec.data) > 0, "incomplete SDK section")
        data = bytearray(sec.data)
        for rel in sec.relocations:
            target = rel.symbol.name
            require(rel.type == 6 and target in symbols, "unexpected SDK relocation")
            leaf.relocate(data, va, rel.offset, rel.type, symbols[target])
        require(pe.read(va, len(data), bool(sec.flags & 0x20)) == data, "SDK mismatch " + name)
        symbols[name] = va
        lib, member = origins[id(obj)]
        verified.append(dict(va=va, size=len(data), kind="data", symbol=name,
                             library=lib, member=member, section=sec.index,
                             relocations=len(sec.relocations)))
    layout = [json.loads(line) for line in IMPORTS.read_text().splitlines() if line.strip()]
    imports, metadata = verify_imports(pe, layout)
    verified.extend(metadata)
    for va, symbol in ((0x4567a0, CREATE), (0x473f32, "_RtlUnwind@16"),
                       (0x473f38, "_DirectDrawCreate@12")):
        verified.append(verify_thunk(pe, imports, va, symbol))
    # The clock methods use the IAT directly. Their bytes belong to CDSApp.
    for va in (0x42e770, 0x42e790):
        opcode, modrm, target = struct.unpack("<BBI", pe.read(va, 6, True))
        require(opcode == 0xff and modrm == 0x15 and target == imports[TIMER]["slot"],
                f"wrong WinMM call at {va:#x}")
    verified.sort(key=lambda s: s["va"])
    require(all(a["va"] + a["size"] <= b["va"] for a, b in zip(verified, verified[1:])),
            "overlapping SDK sections")
    prior = [(address(r["va"]), address(r["va"]) + r["size"]) for r in reserved]
    sections = [s for s in verified
                if not any(a < s["va"] + s["size"] and s["va"] < b for a, b in prior)]
    return dict(sections=sections, imports=list(imports.values()),
                import_bytes=sum(s["size"] for s in sections if s["kind"] == "import"),
                data_bytes=sum(s["size"] for s in sections if s["kind"] == "data"),
                thunk_bytes=sum(s["size"] for s in sections if s["kind"] == "thunk"),
                summary=dict(relocations=sum(s["relocations"] for s in sections),
                             excluded=len(verified) - len(sections)))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true")
    result = verify_all()
    if parser.parse_args().json:
        print(json.dumps(result))
    else:
        print(f"VC8 SDK: {result['data_bytes']} data bytes, "
              f"{result['import_bytes']} import bytes, {result['thunk_bytes']} thunk bytes, "
              f"{result['summary']['relocations']} relocations")
