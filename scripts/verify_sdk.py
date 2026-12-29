"""Replay the VC8 import directory, linker thunks and DirectX data.

The keyboard object array lives in an executable section but contains data.
The short import member describes linkage only. Count its PE thunk separately.
"""
import argparse
import json
import struct

import match_leaf as leaf
import pe_sdk
from eh.funcinfo import PEReader
from pe_sdk import (CREATE, HASHES, IMPORTS, PLATFORM, SDK, TIMER, archive, code_import,
                    indexed_symbols)
from verify_crt import address, require


def verify_imports(pe, layout=None):
    """Replay name order and one-based per-DLL slot order. Slot zero places the DLL name."""
    header, = struct.unpack_from("<I", pe.data, 60)
    opt = header + 24
    base, = struct.unpack_from("<I", pe.data, opt + 28)
    directory, desc_size = struct.unpack_from("<II", pe.data, opt + 104)
    iat, table_size = struct.unpack_from("<II", pe.data, opt + 192)
    tables = pe_sdk.import_tables(layout)
    require((base, base + iat, base + directory) ==
            (pe_sdk.IMAGE_BASE, pe_sdk.IAT_VA, pe_sdk.DIRECTORY_VA)
            and desc_size == tables.descriptor_size and table_size == len(tables.iat),
            "invalid SDK import layout")
    require(pe.read(base + iat, table_size) == tables.iat, "SDK address table mismatch")
    require(pe.read(base + directory, len(tables.directory)) == tables.directory,
            "SDK import directory mismatch")
    sections = [(iat, table_size, "Import address table"),
                (directory, len(tables.directory), "Import directory")]
    return tables.symbols, [dict(va=base + va, size=size, kind="import", symbol=symbol,
                                 relocations=0) for va, size, symbol in sections]


def verify_thunk(pe, imports, va, symbol):
    info = imports[symbol]
    opcode, modrm, slot = struct.unpack("<BBI", pe.read(va, 6, True))
    require(opcode == 0xff and modrm == 0x25, "expected indirect PE32 jump")
    require(slot == info["slot"], "wrong SDK import slot")
    return dict(info, va=va, size=6, kind="thunk", symbol=symbol, relocations=0)


def verify_all(reserved=()):
    pe = PEReader(leaf.reference_image())
    # ResetMembers copies GUID_NULL into both the application and provider IDs.
    # All eight loads must identify the same object, even in a run of zeros.
    for base in (0x43aae8, 0x43ab0c):
        for i in range(4):
            op, addr = struct.unpack("<HI", pe.read(base + 9 * i, 6, True))
            require(op == 0x158b and addr == pe_sdk.NULL_GUID + 4 * i, "wrong GUID_NULL reference")
    verified = []
    for section, data, code in pe_sdk.data_sections():
        require(pe.read(section["va"], len(data), code) == data, "SDK mismatch " + section["symbol"])
        verified.append(section)
    imports, metadata = verify_imports(pe)
    verified.extend(metadata)
    for va, symbol in pe_sdk.THUNKS:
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
