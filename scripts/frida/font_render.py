"""Replay CDSFont against the pinned x86 game on isolated raster copies.

Run python scripts/frida/font_render.py with the environment in trace_leaf.sh.
Use --frames DIR to retain raw frames and the recorded dimensions and stride.
The rebuilt path uses VC8 versions of the image dispatcher, raster kernels
and ATL code page selection.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import threading


ROOT = Path(__file__).resolve().parents[2]
METHODS = {
    "CDSFont": {
        "00437330": "?GetCharWidth@CDSFont@@",
        "00437370": "?DrawChar@CDSFont@@",
        "004375e0": "?LayOutAndRender@CDSFont@@",
    },
    "CDsString": {"00437440": "?Convert@?$CDsNarrowConverter@$0EAA@@@"},
    "CDSImage": {
        "00435c20": "?ColorDistanceL1@CDSColor@@",
        "00435d00": "??$ReadPacked@$00@PixelOps@@",
        "00435e40": "??$WritePacked@$00@PixelOps@@",
        "00435d30": "??$ReadPacked@$01@PixelOps@@",
        "00435e90": "??$WritePacked@$01@PixelOps@@",
        "00435d70": "??$ReadPacked@$03@PixelOps@@",
        "00435ee0": "??$WritePacked@$03@PixelOps@@",
        "00435db0": "??$ReadBytes@$00@PixelOps@@",
        "00435f30": "??$WriteBytes@$00@PixelOps@@",
        "00435dd0": "??$ReadBytes@$01@PixelOps@@",
        "00435f50": "??$WriteBytes@$01@PixelOps@@",
        "00435df0": "??$ReadBytes@$02@PixelOps@@",
        "00435f80": "??$WriteBytes@$02@PixelOps@@",
        "00435e20": "??$ReadBytes@$03@PixelOps@@",
        "00435fb0": "??$WriteBytes@$03@PixelOps@@",
        "004360d0": "?GetPaletteBuffer@IDSImage@@",
        "004360f0": "?GetColorPlane@IDSImage@@",
        "00436110": "?GetPaletteEntry@IDSImage@@",
        "00436130": "?ReadPixel@IDSImage@@",
        "00436160": "?WritePixel@IDSImage@@",
        "004361a0": "?ReadColor@IDSImage@@",
        "00436210": "?FindNearestPaletteIndex@IDSImage@@",
        "00436270": "?WriteColor@IDSImage@@",
        "00436770": "?BlitOpaqueFallback@IDSImage@@",
        "004368d0": "?BlitDispatch@IDSImage@@",
    },
}


def check_pixel_tables(coff):
    """Relocate the three format tables independently of the callback code."""
    import match_leaf as leaf
    from eh.funcinfo import PEReader

    pe = PEReader(leaf.reference_image())
    pixels = {prefix: int(va, 16) for va, prefix in METHODS["CDSImage"].items() if "@PixelOps@@" in prefix}
    for symbol_name, address, length in (("_DAT_004b0030", 0x4b0030, 32),
                                         ("_DAT_004b0050", 0x4b0050, 32),
                                         ("?pixelOps_004b0070@", 0x4b0070, 64)):
        symbol, = (s for s in coff.symbols.values() if s.section > 0 and s.name.startswith(symbol_name))
        section = coff.sections[symbol.section]
        if section.name != ".data" or not section.flags & 0x80000000:
            raise ValueError(f"{symbol_name} must be in writable data")
        data = bytearray(section.data[symbol.value:symbol.value + length])
        for relocation in section.relocations:
            offset = relocation.offset - symbol.value
            if not 0 <= offset < length:
                continue
            if relocation.type != 6 or relocation.addend or offset % 4:
                raise ValueError(f"invalid pixel function pointer at {address + offset:#x}")
            prefix, = (key for key in pixels if relocation.symbol.name.startswith(key))
            leaf.relocate(data, address, offset, relocation.type, pixels.pop(prefix))
        if data != pe.read(address, length):
            raise ValueError(f"{symbol_name} differs from the original table at {address:#x}")
    if pixels:
        raise ValueError("unreferenced pixel callbacks")


def methods(obj, unit):
    from eh.coff import parse

    coff = parse(obj)
    if unit == "CDSImage":
        check_pixel_tables(coff)
    for prefix in METHODS[unit].values():
        symbol, = (s for s in coff.symbols.values() if s.section > 0 and s.name.startswith(prefix))
        section = coff.sections[symbol.section]
        if not section.comdat or symbol.value or not section.data:
            raise ValueError(f"expected a complete method for {prefix}")
        references = []
        for relocation in section.relocations:
            symbol_ref = relocation.symbol
            # Switch table labels are local to the COMDAT. VC8 can renumber
            # their names in the smaller test build.
            target = symbol_ref.value if symbol_ref.section == symbol.section else symbol_ref.name
            references.append((relocation.offset, relocation.type, target))
        yield symbol.name, (section.data, references)


def subset_object(work, name):
    import match_leaf as leaf

    # Avoid linking unrelated font persistence and file system dependencies.
    # Verify the exact text section and every relocation against the full unit.
    unit = ROOT / f"src/bulanci/{name}.cpp"
    source = unit.read_text()
    parts = [source.split("// !PROLOGUE END")[0]]
    if name == "CDsString":
        start = source.index("template<int Capacity>\nvoid CDsNarrowConverter")
        parts.append(source[start:source.index("// !FUNC", start)])
    for va in METHODS[name]:
        marker = f"// !FUNC 0x{va}"
        body, = re.findall(marker + r" BEGIN(.*?)" + marker + r" END", source, re.S)
        parts.append(body)
    subset = work / unit.name
    subset.write_text("\n".join(parts))
    complete = dict(methods(leaf.compile_unit(unit), name))
    obj = leaf.compile_unit(subset, inline_level=1)
    for symbol, data in methods(obj, name):
        if complete[symbol] != data:
            raise ValueError(f"test object differs from the game unit for {symbol}")
    return obj


def build_adapter(work):
    import match_leaf as leaf

    objects = []
    for name in (*METHODS, "ATL", "ATLThreadACP", "CDSRect", "CDSRasterBlit", "font_render"):
        if name in METHODS:
            obj = subset_object(work, name)
        else:
            source = (Path(__file__).with_suffix(".cpp") if name == "font_render" else
                      ROOT / f"src/bulanci/{name}.cpp")
            obj = leaf.compile_unit(source)
        path = work / f"{name}.obj"
        path.write_bytes(obj)
        objects.append(path.name)
    vc = leaf.MAIN_REPO_ROOT / "tools/msvc8"
    subprocess.run(["wine", str(vc / "Bin/link.exe"), "/nologo", "/dll", "/opt:ref",
                    "/libpath:" + leaf.winpath(vc / "Lib"), "/out:font_render.dll",
                    *objects, "kernel32.lib"], cwd=work, check=True)


def run_game(work, output):
    import frida

    exe = work / "bulanci.exe"
    if hashlib.sha256(exe.read_bytes()).hexdigest() != "2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39":
        raise ValueError("unexpected executable")
    config = dict(dll=str(work / "font_render.dll"), capture=bool(output), count=24)
    source = Path(__file__).with_suffix(".js").read_text(encoding="utf-8")
    done = threading.Event()
    errors = []
    frames = []
    dispatch = []

    def observe(event, data):
        if event["type"] != "send":
            errors.append(event.get("stack", str(event)))
            done.set()
            return
        record = event["payload"]
        if data:
            (output / (record["name"] + ".raw")).write_bytes(data)
        elif record.get("done"):
            done.set()
        elif "pairs" in record:
            dispatch.append(record)
        else:
            frames.append(record)

    pid = frida.spawn([str(exe)], cwd=str(work))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda *_: done.set())
        agent = session.create_script(source.replace("OPTIONS", json.dumps(config)))
        agent.on("message", observe)
        agent.load()
        if not done.is_set():
            frida.resume(pid)
            done.wait(60)
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass
    if errors:
        raise RuntimeError(errors[0])
    if output:
        (output / "frames.json").write_text(json.dumps(frames, indent=2))
    live = [f for f in frames if f["name"].startswith("live")]
    changed = [f for f in live if f["changed"]]
    probes = [f for f in frames if f not in live]
    if len(live) != config["count"] or not changed or len(probes) != 17:
        raise RuntimeError(f"incomplete font comparison {len(live)}, {len(changed)}, {len(probes)}")
    if not any(f["width"] == 800 and f["height"] == 600 for f in changed):
        raise RuntimeError("no text on the full game display")
    if any(f["bytes"] and not f["changed"] for f in probes):
        raise RuntimeError("an additional draw case did not change any pixels")
    print(f"{len(live)} game calls, {len(changed)} changed surfaces, {len(probes)} additional cases")
    if len(dispatch) != 1 or dispatch[0]["pairs"] != 784 or not dispatch[0]["changed"]:
        raise RuntimeError(f"incomplete blit verification {dispatch}")
    if dispatch[0]["stores"] != 7 * 3 * 24 * 12 * 3:
        raise RuntimeError(f"incomplete pixel verification {dispatch}")
    print(f"{dispatch[0]['stores']} pixel writes checked before and after across seven formats")
    print(f"784 raster comparisons, {dispatch[0]['changed']} changed buffers across 49 format pairs")
    print("All bounds, clips and pixel buffers agree.")


def main():
    if sys.argv[1:2] == ["--game"]:
        run_game(Path(sys.argv[2]), Path(sys.argv[3]) if len(sys.argv) > 3 else None)
        return
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frames", type=Path)
    args = parser.parse_args()
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf

    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    os.environ.setdefault("WINEDEBUG", "-all")
    env = dict(os.environ, WINEPREFIX=str(runtime / "wine"), LIBGL_ALWAYS_SOFTWARE="1")
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "bulanci.exe").write_bytes(leaf.reference_image())
        build_adapter(work)
        command = ["flock", "-o", str(runtime / "trace.lock"), "xvfb-run", "-a", "-s",
                   "-screen 0 1024x768x16", "wine", str(runtime / "python.exe"),
                   leaf.winpath(Path(__file__)), "--game", leaf.winpath(work)]
        if args.frames:
            args.frames.mkdir(parents=True, exist_ok=True)
            command.append(leaf.winpath(args.frames))
        subprocess.run(command, env=env, check=True)


if __name__ == "__main__":
    main()
