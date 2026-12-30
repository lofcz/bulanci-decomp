"""Compile a unit with VC8 and compare a contiguous function to the original PE.

python scripts/match_leaf.py 0x422500 65 src/bulanci/GameSound.cpp --symbol '?GetPan@GameSound@@YAHPBUtagRECT@@@Z'

Use the reviewed VA and byte count. Omit --symbol for single-function units.
Pass --bind _name=0xVA for each referenced symbol, including import slots.
This only verifies the selected code range, not data, EH tables or callees.
"""

import argparse
import csv
from functools import lru_cache
import hashlib
import os
from pathlib import Path
import struct
import subprocess
import tempfile

from _state_root import MAIN_REPO_ROOT
import library_build
import release

ROOT = Path(__file__).resolve().parents[1]
# A source archive can sit below an unrelated .git directory. Prefer the
# local toolchain, falling back to the main checkout for linked worktrees.
TOOLS = ROOT / "tools"
if not (TOOLS / "msvc8/Bin/cl.exe").is_file():
    TOOLS = MAIN_REPO_ROOT / "tools"
IMAGE = ROOT / release.INFO["image"]
MAPPING = ROOT / "config/bulanci/mapping.csv"
SHA1 = release.INFO["sha1"]


def mapped_ranges():
    with MAPPING.open(encoding="utf-8-sig", newline="") as stream:
        for row in csv.reader(stream, delimiter=";"):
            if row:
                yield release.address(int(row[2], 16)), int(row[3], 16)


@lru_cache(maxsize=1)
def reference_image():
    pe = IMAGE.read_bytes()
    if hashlib.sha1(pe).hexdigest() != SHA1:
        raise ValueError(f"{IMAGE} is not the reference build")
    return pe


def original(va, size):
    pe = reference_image()
    header, = struct.unpack_from("<I", pe, 0x3C)
    count, opt_size = struct.unpack_from("<H12xH", pe, header + 6)
    base, = struct.unpack_from("<I", pe, header + 24 + 28)
    for i in range(count):
        pos = header + 24 + opt_size + 40 * i
        length, rva, raw_size, ptr, flags = struct.unpack_from("<4I12xI", pe, pos + 8)
        offset = va - base - rva
        if flags & 0x20000000 and offset >= 0 and 0 < size <= min(length, raw_size) - offset:
            return pe[ptr + offset:ptr + offset + size]
    raise ValueError("range outside file-backed executable code")


def winpath(path):
    path = path.resolve()
    return str(path) if os.name == "nt" else "Z:" + str(path).replace("/", "\\")


def compiler_flags(unit, inline_level=None):
    # /EHsc drops a string unwind state across a C call in the file
    # stream destructor. /EHs retains the original handler.
    exceptions = "/EHs" if unit == "CDSFileStream" else "/EHsc"
    # The three adjacent ATL code-page routines are packed without
    # alignment at 428886, 4288eb and 4288ef in the library build.
    flags = ["/O1" if unit == "ATLThreadACP" else "/O2", "/GR", exceptions, "/Gy", "/Z7", "/W3"]
    # Automatic inlining erases calls retained in the PE. Recheck both
    # modes on complete units with inline_audit.py when ownership changes.
    if unit:
        # VC8 legacy CRT interfaces: _wcslwr, wcsncpy, three-argument _vswprintf.
        flags.extend(("/D__STDC_WANT_SECURE_LIB__=0", "/D_CRT_NON_CONFORMING_SWPRINTFS"))
        if release.INFO["define"]:
            flags.append(f"/DBULANCI_RELEASE={release.INFO['define']}")
        if inline_level is None:
            inline_level = 1
    if inline_level is not None:
        if inline_level not in (0, 1, 2):
            raise ValueError("invalid inline level")
        flags.append(f"/Ob{inline_level}")
    # VC8 requires /arch:SSE for the CMOV instructions at 407689, 42d81b,
    # 42f290 and 43a324. Other units retain the default branch sequences.
    if unit in {"CBulanek", "CColorSwitch", "CRadio", "CDSAudioPlayer", "CDSChain", "CDSImage",
                "CDSScript", "CDsString", "CDSVideoPlayer", "CDSView",
                "CDSWorkingThread", "CGame", "CGaming", "GameSound", "IDSUpdated"}:
        flags.append("/arch:SSE")
    return flags + library_build.client_flags(unit)


def compile_unit(source, *, log=None, inline_level=None, dependencies=False):
    # /Gy gives each function a section. /Z7 avoids shared PDB writes.
    tools = TOOLS
    includes = [ROOT / "include", ROOT / "include/bulanci", tools / "msvc8/Include",
                tools / "msvc8/PlatformSDK/Include", tools]
    env = os.environ.copy()
    env.setdefault("WINEDEBUG", "-all")
    for key in ("CL", "_CL_", "INCLUDE"):
        env.pop(key, None)
    with tempfile.TemporaryDirectory() as work:
        obj = Path(work) / "unit.obj"
        cmd = [] if os.name == "nt" else ["wine"]
        source = source.resolve()
        engine = source.parent == ROOT / "src/bulanci"
        flags = compiler_flags(source.stem if engine else None, inline_level)
        if source.is_relative_to(ROOT / "third_party"):
            if source.relative_to(ROOT).as_posix() not in library_build.sources():
                raise ValueError(f"unlisted library source {source}")
            package = source.parent.name
            flags = library_build.flags(package, source.name)
            directory = library_build.prepare(package, Path(work))
            source = directory / source.name
            includes = [directory, *includes[2:4]]
            if package == library_build.MAD:
                includes.insert(0, directory / "msvc++")
        elif engine:
            packages = library_build.CLIENTS.get(source.stem, ())
            includes[:0] = [library_build.prepare(pkg, Path(work)) for pkg in packages]
        cmd += [str(tools / "msvc8/Bin/cl.exe"), "/nologo", "/c", *flags, "/Fo" + winpath(obj)]
        if dependencies:
            cmd.append("/showIncludes")
        cmd += ["/I" + winpath(directory) for directory in includes]
        subprocess.run(cmd + [winpath(source)], cwd=work, env=env, check=True,
                       stdout=log, stderr=subprocess.STDOUT if log is not None else None)
        return obj.read_bytes()


def relocate(code, va, site, kind, target):
    addend, = struct.unpack_from("<I", code, site)
    if kind == 0x14:  # IMAGE_REL_I386_REL32
        target -= va + site + 4
    elif kind != 0x06:  # IMAGE_REL_I386_DIR32
        raise ValueError(f"unsupported i386 relocation {kind:#x}")
    struct.pack_into("<I", code, site, (target + addend) & 0xFFFFFFFF)


@lru_cache(maxsize=8)
def _coff_info(obj):
    machine, sections, table, count, optional = struct.unpack_from("<HH4xIIH", obj)
    if machine != 0x14C or optional:
        raise ValueError("expected an i386 COFF object")
    strings = table + 18 * count
    names = {}
    local = {}
    private = set()
    candidates = []
    i = 0
    while i < count:
        raw, value, section, typ, storage, aux = struct.unpack_from("<8sIhHBB", obj, table + 18*i)
        if raw.startswith(b"\0" * 4):
            start = strings + int.from_bytes(raw[4:], "little")
            raw = obj[start:obj.index(b"\0", start)]
        name = names[i] = raw.rstrip(b"\0").decode("latin1")
        if 0 < section <= sections and typ == 0x20 and storage in (2, 3):
            candidates.append((name, section, value))
            if storage == 3:
                private.add(name)
        if 0 < section <= sections and typ == 0 and storage in (3, 6):
            local[i] = section, value
        i += 1 + aux
    return names, candidates, local, private


def coff_symbols(obj):
    return _coff_info(obj)[:3]


def private_functions(obj):
    """Names with IMAGE_SYM_CLASS_STATIC linkage are scoped to their object."""
    return _coff_info(obj)[3]


def function(obj, va, symbol, bindings, *, calls=None):
    names, candidates, local = coff_symbols(obj)
    selected = [c for c in candidates if symbol is None or c[0] == symbol]
    if len(selected) != 1:
        raise ValueError("select one --symbol from " + ", ".join(c[0] for c in candidates))
    name, section, value = selected[0]
    pos = 20 + 40 * (section - 1)
    size, ptr, rel, nrel, flags = struct.unpack_from("<III4xH2xI", obj, pos + 16)
    if value or not size or flags & 0x1020 != 0x1020 or flags & 0x01000000:
        raise ValueError("expected a complete /Gy code COMDAT without relocation overflow")
    # VC8 can label an inline catch funclet inside its owning code section.
    for other, sec, offset in candidates:
        if sec == section and other != name:
            suffix = other.removeprefix("__catch$" + name + "$")
            if not (suffix.isdecimal() and suffix != other and 0 < offset < size):
                raise ValueError("multiple functions in one code section")
    code = bytearray(obj[ptr:ptr + size])
    for i in range(nrel):
        site, index, kind = struct.unpack_from("<IIH", obj, rel + 10*i)
        ref = names[index]
        target = bindings.get(ref)
        if ref == name:
            target = va
        elif index in local and local[index][0] == section:
            offset = local[index][1]
            if offset >= size:
                raise ValueError("local label outside code section")
            if target is not None and target != va + offset:
                raise ValueError(f"binding conflicts with local label {ref}")
            target = va + offset
        if target is None:
            raise ValueError(f"missing --bind {ref}=VA at +{site:#x}")
        relocate(code, va, site, kind, target)
        if calls is not None and kind == 0x14 and site and code[site - 1] in (0xE8, 0xE9):
            displacement, = struct.unpack_from("<i", code, site)
            calls[va + site - 1] = (va + site + 4 + displacement) & 0xFFFFFFFF
    return name, bytes(code)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("va", type=lambda n: int(n, 0))
    parser.add_argument("size", type=lambda n: int(n, 0))
    parser.add_argument("source", type=Path)
    parser.add_argument("--symbol")
    parser.add_argument("--bind", action="append", default=[], metavar="SYMBOL=VA")
    args = parser.parse_args()
    try:
        bindings = {}
        for item in args.bind:
            key, addr = item.rsplit("=", 1)
            if key in bindings or not 0 <= int(addr, 0) <= 0xFFFFFFFF:
                raise ValueError(f"duplicate or invalid binding {item}")
            bindings[key] = int(addr, 0)
        expected = original(args.va, args.size)
        name, code = function(compile_unit(args.source), args.va, args.symbol, bindings)
    except (ValueError, OSError, subprocess.CalledProcessError, struct.error) as error:
        parser.error(str(error))
    if code == expected:
        print(f"MATCH {args.va:#010x} {name} ({len(code)} bytes)")
        return 0
    pos = next((i for i, (x, y) in enumerate(zip(expected, code)) if x != y),
               min(len(expected), len(code)))
    print(f"DIFF {args.va:#010x} {name} first difference +{pos:#x}")
    print(f"original ({len(expected)} bytes) {expected[pos:pos+16].hex(' ')}")
    print(f"compiled ({len(code)} bytes) {code[pos:pos+16].hex(' ')}")
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
