"""Replay the VC8 IJG units and locate their constant tables from PE operands."""

from collections import defaultdict
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
import check_matches
import match_leaf as leaf
import library_build as lib


def roundtrip(directory, vc, env):
    """Link the staged codec with the engine callbacks and a memory stream."""
    src = leaf.ROOT / "src/bulanci"
    image = src / "CDSJpegImage.cpp"
    # Select InitSource through jinit_memory_mgr by address so changes in
    # definition order cannot pull the image renderer into this codec test.
    prologue = image.read_text().split("// !PROLOGUE END")[0]
    methods = check_matches.markers(image)
    managers = "\n".join(body for va in sorted(methods) if 0x431440 <= va <= 0x431a70
                         for body in methods[va])
    (directory / "callbacks.cpp").write_text(prologue + "\n" + managers)
    runner = [] if os.name == "nt" else ["wine"]
    includes = [directory, leaf.ROOT / "include", leaf.ROOT / "include/bulanci",
                vc / "Include", vc / "PlatformSDK/Include", vc.parent]
    cl = runner + [str(vc / "Bin/cl.exe"), "/nologo", "/c", "/MT"]
    cl += ["/I" + leaf.winpath(path) for path in includes]

    def run(args):
        subprocess.run(args, cwd=directory, env=env, check=True, timeout=120)

    run(cl + leaf.compiler_flags("CDSJpegImage") +
        ["callbacks.cpp", leaf.winpath(src / "CDSAllocator.cpp")])
    # The test catches an engine exception propagated through IJG's C API.
    run(cl + ["/O2", "/W3", "/EHs", leaf.winpath(Path(__file__).with_name("roundtrip.cpp"))])
    run(runner + [str(vc / "Bin/link.exe"), "/nologo", "/OPT:REF", "/OUT:roundtrip.exe",
                  "/LIBPATH:" + leaf.winpath(vc / "Lib"),
                  "/LIBPATH:" + leaf.winpath(vc / "PlatformSDK/Lib"),
                  *sorted(p.name for p in directory.glob("*.obj")), "kernel32.lib"])
    run(runner + [str(directory / "roundtrip.exe")])


def build(units):
    """Stage the checksummed sources once and compile each language separately."""
    groups = defaultdict(list)
    for source in units:
        filename = Path(source).name
        groups[tuple(lib.flags(lib.JPEG, filename))].append(filename)
    vc = leaf.MAIN_REPO_ROOT / "tools/msvc8"
    env = {k: v for k, v in os.environ.items()
           if k not in ("CL", "_CL_", "INCLUDE", "LIB", "LINK", "_LINK_")}
    env.setdefault("WINEDEBUG", "-all")
    with tempfile.TemporaryDirectory() as work:
        directory = lib.prepare(lib.JPEG, Path(work))
        includes = (directory, vc / "Include", vc / "PlatformSDK/Include")
        for flags, files in groups.items():
            cmd = [] if os.name == "nt" else ["wine"]
            cmd += [str(vc / "Bin/cl.exe"), "/nologo", "/c", *flags]
            cmd += ["/I" + leaf.winpath(path) for path in includes]
            subprocess.run(cmd + sorted(files), cwd=directory, env=env, check=True)
        objects = {f.stem: f.read_bytes() for f in directory.glob("*.obj")}
        roundtrip(directory, vc, env)
        return objects


def constant_bytes(obj, names):
    """Check individual COFF symbols independently of table and object order."""
    sections, table = struct.unpack_from("<H4xI", obj, 2)
    symbols = defaultdict(list)
    for index, name in names.items():
        offset, section = struct.unpack_from("<Ih", obj, table + 18 * index + 8)
        if section > 0 and not name.startswith("."):
            symbols[section].append((offset, name))
    for section in range(1, sections + 1):
        kind, size, ptr = struct.unpack_from("<8s8xII", obj, 20 + 40 * (section - 1))
        if not size or kind.rstrip(b"\0") not in (b".data", b".rdata", b".bss"):
            continue
        entries = sorted(symbols[section])
        assert ptr and entries and entries[0][0] == 0, (kind, section)
        for (start, name), (end, _) in zip(entries, entries[1:] + [(size, "")]):
            data = obj[ptr + start:ptr + end]
            # IJG's Huffman length counts and AC values have alignment gaps.
            length = 17 if name.startswith("?bits_") else 162 if name.startswith("?val_ac_") else len(data)
            assert 0 < length <= len(data) and not any(data[length:]), name
            yield name, data[:length]


def read_constants(pe, va, length):
    header, = struct.unpack_from("<I", pe, 0x3c)
    count, optional = struct.unpack_from("<H12xH", pe, header + 6)
    base, = struct.unpack_from("<I", pe, header + 24 + 28)
    for i in range(count):
        section = header + 24 + optional + 40 * i
        name, size, rva, raw_size, ptr = struct.unpack_from("<8sIIII", pe, section)
        offset = va - base - rva
        if name.rstrip(b"\0") == b".rdata" and 0 <= offset <= min(size, raw_size) - length:
            return pe[ptr + offset:ptr + offset + length]
    raise ValueError(f"constant outside PE .rdata at {va:#x}")


def key(unit, name):
    # This array is defined by jutils and referenced by both codecs.
    return ("jutils" if name == "_jpeg_natural_order" else unit, name)


def main():
    if not __debug__:
        raise RuntimeError("Run without -O so byte checks are enabled")
    manifest = leaf.ROOT / "config/bulanci/matches.jsonl"
    units = defaultdict(list)
    for row in map(json.loads, manifest.read_text().splitlines()):
        if row["source"].startswith("third_party/jpeg-6b/"):
            units[row["source"]].append(row)

    pe = leaf.reference_image()
    objects = build(units)
    code_symbols = {row["symbol"] for rows in units.values() for row in rows}
    constants = {}
    addresses = {}
    functions = code_size = references = 0
    for source, rows in sorted(units.items()):
        unit = Path(source).stem
        obj = objects[unit]
        names, candidates, _ = leaf.coff_symbols(obj)
        for name, data in constant_bytes(obj, names):
            constants[unit, name] = data
        sections = {name: section for name, section, offset in candidates if not offset}
        for row in rows:
            va = int(row["va"], 0)
            symbol = row["symbol"]
            bindings = {k: int(str(v), 0) for k, v in row["bindings"].items()}
            original = leaf.original(va, row["size"])
            _, code = leaf.function(obj, va, symbol, bindings)
            assert code == original, (unit, symbol, hex(va))
            functions += 1
            code_size += len(code)

            # Recover each DIR32 target independently of the manifest binding.
            pos = 20 + 40 * (sections[symbol] - 1)
            ptr, reloc, count = struct.unpack_from("<II4xH", obj, pos + 20)
            for i in range(count):
                site, index, kind = struct.unpack_from("<IIH", obj, reloc + 10 * i)
                name = names[index]
                if kind != 6 or name not in bindings or name == "___security_cookie":
                    continue
                addend, = struct.unpack_from("<I", obj, ptr + site)
                operand, = struct.unpack_from("<I", original, site)
                target = (operand - addend) & 0xffffffff
                if name in sections or name in code_symbols:
                    continue
                label = key(unit, name)
                assert target == addresses.setdefault(label, target) == bindings[name], label
                references += 1

    # Both gamma initializers use FLD1, leaving their 1.0 constants unreferenced.
    unused = {(u, "__real@3ff0000000000000") for u in ("jcapimin", "jdapimin")}
    assert set(constants) - addresses.keys() == unused
    for label in unused:
        assert constants[label] == struct.pack("<d", 1.0)
    end = data_size = 0
    for label, va in sorted(addresses.items(), key=lambda pair: pair[1]):
        data = constants[label]
        assert va >= end and read_constants(pe, va, len(data)) == data, (label, hex(va))
        end = va + len(data)
        data_size += len(data)
    assert (len(units), functions, code_size) == (39, 260, 70791)
    assert (len(addresses), data_size, references) == (31, 2236, 90)
    print(f"{functions} functions in {len(units)} units ({code_size} bytes)")
    print(f"{len(addresses)} constants ({data_size} bytes), {references} verified references")


if __name__ == "__main__":
    main()
