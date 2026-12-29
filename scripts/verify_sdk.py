"""Verify DirectInput, DirectPlay and WinMM against the bundled x86 SDKs.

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
from verify_crt import address, iter_members, named_imports, require


SDK = leaf.MAIN_REPO_ROOT / "tools/dxsdk_feb2007/Lib/x86"
PLATFORM = leaf.MAIN_REPO_ROOT / "tools/msvc8/PlatformSDK/Lib"
HASHES = {
    "dxguid.lib": "aac4a22574ca63a78cb69df6ba9b6c18da1a7c3212eb417d49bd7bf56be89448",
    "dinput.lib": "1610f36adfa944b5716020ea501aa23d0de7209e3627a6e0115de183958fb3f2",
    "WinMM.Lib": "7964d85ac35ba37829058093927ba0f22c08b5d506c512b552c54bc1a2db6202",
}
KEYBOARD = r"obj\i386\dilib2.obj"
GUIDS = r"obj\i386\dxguid.obj"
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


def library(name):
    directory = PLATFORM if name == "WinMM.Lib" else SDK
    raw = (directory / name).read_bytes()
    require(hashlib.sha256(raw).hexdigest() == HASHES[name], "unexpected " + name)
    return list(iter_members(raw))


def object_member(members, name):
    bodies = [body for key, body in members if key == name]
    require(len(bodies) == 1, "missing or ambiguous SDK member " + name)
    return parse(bodies[0])


def code_import(members, decorated):
    # Short import objects share a DLL member name. Select by decorated name.
    matches = []
    for member, body in members:
        if len(body) < 20 or not body.startswith(b"\0\0\xff\xff"):
            continue
        version, machine, _, length, _, flags = struct.unpack_from("<HHIIHH", body, 4)
        symbol, dll, tail = body[20:].split(b"\0", 2)
        if symbol.decode("ascii") != decorated:
            continue
        require((version, machine, length, flags) == (0, 0x14c, len(body) - 20, 12)
                and not tail and dll.decode("ascii") == member, "invalid SDK code import")
        # IMPORT_OBJECT_NAME_UNDECORATE strips the stdcall prefix and suffix.
        matches.append((member, decorated[1:].split("@")[0]))
    require(len(matches) == 1, "missing or ambiguous SDK import")
    return matches[0]


def verify_timer(pe):
    """The two clock methods call through the IAT without a linker thunk."""
    timer = code_import(library("WinMM.Lib"), TIMER)
    slot = 0x47f1fc
    require(named_imports(pe).get(slot) == timer, "wrong WinMM import slot")
    for va in (0x42e770, 0x42e790):
        opcode, modrm, target = struct.unpack("<BBI", pe.read(va, 6, True))
        require(opcode == 0xff and modrm == 0x15 and target == slot,
                f"wrong WinMM call at {va:#x}")
    return dict(library="WinMM.Lib", member=timer[0], symbol="__imp_" + TIMER, slot=slot)


def verify_thunk(pe, members):
    dll, export = code_import(members, CREATE)
    va = 0x4567a0
    opcode, modrm, slot = struct.unpack("<BBI", pe.read(va, 6, True))
    require(opcode == 0xff and modrm == 0x25, "expected indirect PE32 jump")
    require(named_imports(pe).get(slot) == (dll, export), "wrong DirectInput import slot")
    return dict(va=va, size=6, kind="thunk", library="dinput.lib", member=dll,
                symbol=CREATE, slot=slot, relocations=0)


def verify_all(reserved=()):
    pe = PEReader(leaf.reference_image())
    inputs = library("dinput.lib")
    guids = object_member(library("dxguid.lib"), GUIDS)
    keyboard = object_member(inputs, KEYBOARD)
    symbols = {}
    verified = []
    for obj, name, va in (
        *((guids, symbol, addr) for symbol, addr in DIRECTPLAY),
        (guids, "_GUID_SysKeyboard", 0x486d70),
        (guids, "_GUID_Key", 0x486d80),
        (keyboard, "_c_rgodfDIKeyboard", 0x4557a0),
        (keyboard, "_c_dfDIKeyboard", 0x48af54),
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
        verified.append(dict(va=va, size=len(data), kind="data", symbol=name,
                             library="dxguid.lib" if obj is guids else "dinput.lib",
                             member=GUIDS if obj is guids else KEYBOARD, section=sec.index,
                             relocations=len(sec.relocations)))
    verified.append(verify_thunk(pe, inputs))
    prior = [(address(r["va"]), address(r["va"]) + r["size"]) for r in reserved]
    sections = [s for s in verified
                if not any(a < s["va"] + s["size"] and s["va"] < b for a, b in prior)]
    return dict(sections=sections, imports=[verify_timer(pe)],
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
              f"{result['thunk_bytes']} import thunk bytes, "
              f"{result['summary']['relocations']} relocations")
