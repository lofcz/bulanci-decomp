"""Incremental VC8 build of the game using the supplied retail data.

Run python scripts/build_game.py. The executable and linker map are written
under build/native. VC8 links the rebuilt game and codecs against the
bundled CRT and SDK libraries.
"""

import argparse
import csv
import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile

import check_matches
import check_startup
from eh.funcinfo import PEReader
import library_build
import match_leaf as leaf

ROOT = leaf.ROOT
TOOLS = leaf.MAIN_REPO_ROOT / "tools"
VC = TOOLS / "msvc8"
SDK = VC / "PlatformSDK/Lib"
DX = TOOLS / "dxsdk_feb2007/Lib/x86"
OUT = ROOT / "build/native"
UNITS = ROOT / "config/bulanci/units_listing.csv"


def sources():
    with UNITS.open() as f:
        units = [ROOT / "src/bulanci" / (row[0] + ".cpp") for row in csv.reader(f) if row]
    # minimad is the standalone sample player. The game has its own conversion.
    units.extend(ROOT / name for name in sorted(library_build.sources())
                 if name != f"third_party/{library_build.MAD}/minimad.c")
    names = {path.stem.lower() for path in units}
    if len(names) != len(units):
        raise ValueError("object names must be distinct")
    return units


def object_order(units):
    """Keep the original order of game objects that carry initializers."""
    startup = check_startup.ORDER.read_text().splitlines()
    files = {path.stem + ".obj" for path in units if path.suffix == ".cpp"}
    if len(startup) != len(set(startup)) or set(startup) - files:
        raise ValueError("missing or duplicate startup object")
    first = {}
    for va, row in check_matches.submissions().items():
        first.setdefault(Path(row["source"]).stem + ".obj", va)
    return startup + sorted(files - set(startup), key=lambda n: (first.get(n, 1 << 32), n))


def codec_archives(units):
    """Let LINK extract codec members on demand, as it does for the CRT."""
    archives = {library_build.MAD: "libmad.lib", library_build.JPEG: "jpeg.lib",
                library_build.ZLIB: "zlib.lib"}
    members = {lib: [] for lib in archives.values()}
    for path in sorted(units):
        if path.suffix == ".c":
            members[archives[path.parent.name]].append(path.stem + ".obj")
    return members


def build_environment():
    env = dict(os.environ)
    env.setdefault("WINEDEBUG", "-all")
    for key in ("LINK", "_LINK_", "LIB", "LIBPATH"):
        env.pop(key, None)
    return env


def compile_object(source, target):
    # Ninja needs host paths for /showIncludes, not Wine drive-letter paths.
    # Inputs to temporary library stages are explicit edges in write_graph().
    with tempfile.TemporaryFile() as log:
        try:
            data = leaf.compile_unit(source, log=log, dependencies=True)
        finally:
            log.seek(0)
            diagnostics = []
            for line in log.read().decode("latin1").splitlines():
                if line.startswith("Note: including file:"):
                    path = check_matches.include_path(line.partition("file:")[2].strip())
                    if path is not None:
                        print("Note: including file:", path)
                elif line != source.name:
                    diagnostics.append(line)
                    print(line, file=sys.stderr)
    if any(re.search(r"\bwarning [CD]\d{4}:", line) for line in diagnostics):
        raise ValueError(f"{source.name} emitted a compiler warning")
    target.write_bytes(data)


def write_graph(units):
    from ninja_syntax import Writer

    script = Path(__file__).resolve()
    with (OUT / "build.ninja").open("w") as stream:
        writer = Writer(stream)
        writer.variable("python", f'"{sys.executable}"')
        writer.variable("script", f'"{script}"')
        writer.rule("vc8", "$python $script --compile $in $out", deps="msvc",
                    description="VC8 $out")
        librarian = VC / "Bin/lib.exe"
        prefix = "" if os.name == "nt" else "wine "
        writer.rule("archive", prefix + f'"{librarian}" /nologo /out:$out $in',
                    description="LIB $out")
        for path in units:
            inputs = library_build.inputs(path) | {
                script, Path(leaf.__file__), Path(library_build.__file__), VC / "Bin/cl.exe"}
            inputs.discard(path)
            writer.build(path.stem + ".obj", "vc8", str(path),
                         implicit=sorted(str(p) for p in inputs))
        for archive, members in codec_archives(units).items():
            writer.build(archive, "archive", members, implicit=str(librarian))


def resources(image):
    """Read the three numeric resource levels (type, ID, language) in this PE32."""
    pe = PEReader(image)
    optional = struct.unpack_from("<I", image, 60)[0] + 24
    base, = struct.unpack_from("<I", image, optional + 28)
    rva, size = struct.unpack_from("<II", image, optional + 112)
    directory = pe.read(base + rva, size)

    def walk(offset, path):
        named, count = struct.unpack_from("<HH", directory, offset + 12)
        if named:
            raise ValueError("expected numeric resource IDs")
        for i in range(count):
            name, entry = struct.unpack_from("<II", directory, offset + 16 + 8 * i)
            key = path + (name,)
            if len(key) < 3 and entry & 0x80000000:
                yield from walk(entry & 0x7fffffff, key)
            elif len(key) == 3 and entry < len(directory):
                address, length = struct.unpack_from("<II", directory, entry)
                yield key, pe.read(base + address, length)
            else:
                raise ValueError("invalid resource directory")

    items = {}
    for key, data in walk(0, ()):
        if key in items or key[0] not in (3, 14, 24):
            raise ValueError(f"unexpected resource {key}")
        items[key] = data
    return items


def resource_file(items):
    """Win32 .res records for VC8 link.exe, starting with the required null header."""
    out = bytearray()
    for (kind, name, lang), data in [((0, 0, 0), b""), *items.items()]:
        out.extend(struct.pack("<IIHHHHIHHII", len(data), 32, 0xffff, kind, 0xffff, name,
                               0, 0x1030 if kind else 0, lang, 0, 0))
        out.extend(data)
        out.extend(bytes(-len(out) % 4))
    return out


def pack_offset(image):
    # OpenPackStream checks the first million DWORDs at page boundaries.
    offset = next((p for p in range(0, min(len(image), 4000000), 4096)
                   if image[p:p + 4] == b"GZIP"), None)
    if offset is None:
        raise ValueError("missing embedded game pack")
    return offset


def append_pack(image, reference):
    """Include just the resource overlay and keep it discoverable by OpenPackStream."""
    data = reference[pack_offset(reference):]
    offset = (len(image) + 4095) & ~4095
    packed = image.ljust(offset, b"\0") + data
    if pack_offset(packed) != offset:
        raise ValueError("game cannot locate its embedded resources")
    return packed


def link(units, live):
    reference = leaf.reference_image()
    original_resources = resources(reference)
    (OUT / "game.res").write_bytes(resource_file(original_resources))
    libraries = [VC / "Lib/libcmt.lib", VC / "Lib/kernel32.lib",
                 *(SDK / (name + ".Lib") for name in
                   ("User32", "Gdi32", "AdvAPI32", "Ole32", "WinMM", "Uuid")),
                 *(DX / (name + ".lib") for name in ("dinput", "ddraw", "dxguid"))]
    # VC8's default folding with /OPT:REF preserves the original virtual
    # method identities. Explicit /OPT:ICF also merges distinct EH handlers.
    args = ["/NOLOGO", "/MACHINE:X86", "/SUBSYSTEM:WINDOWS,4.0", "/INCREMENTAL:NO",
            "/OPT:REF", "/NODEFAULTLIB", "/MANIFEST:NO", "/BASE:0x400000",
            "/FILEALIGN:4096", "/MAP:bulanci.map", "/OUT:engine.exe", *object_order(units),
            "game.res", *(f'"{leaf.winpath(path)}"' for path in libraries), *codec_archives(units)]
    (OUT / "game.rsp").write_bytes(("\r\n".join(args) + "\r\n").encode("ascii"))
    command = [] if os.name == "nt" else ["wine"]
    command.extend([str(VC / "Bin/link.exe"), "@game.rsp"])
    result = subprocess.run(command, cwd=OUT, env=build_environment(), stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT)
    (OUT / "link.log").write_bytes(result.stdout)
    if result.stdout:
        print(result.stdout.decode("latin1").rstrip())
    result.check_returncode()
    image = (OUT / "engine.exe").read_bytes()
    if resources(image) != original_resources:
        raise ValueError("linked icons or manifest differ from the input")
    check_startup.verify(image, OUT / "bulanci.map", live)
    packed = append_pack(image, reference)
    temporary = OUT / "bulanci.tmp"
    temporary.write_bytes(packed)
    temporary.replace(OUT / "bulanci.exe")
    print(f"Built {OUT / 'bulanci.exe'} from {len(units)} objects, pack at {pack_offset(packed):#x}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("-j", "--jobs", type=int, default=4)
    parser.add_argument("--live", action="store_true", help="use active ledgers for startup checks")
    parser.add_argument("--objects", action="store_true", help="compile only")
    parser.add_argument("--compile", nargs=2, type=Path, help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.compile:
        compile_object(*args.compile)
        return
    units = sources()
    OUT.mkdir(exist_ok=True, parents=True)
    write_graph(units)
    build = subprocess.run(["ninja", "-j", str(args.jobs)], cwd=OUT, env=build_environment())
    if build.returncode:
        raise SystemExit(build.returncode)
    if not args.objects:
        link(units, args.live)


if __name__ == "__main__":
    main()
