"""Verify all nine fill operations in the supplied PE and present their swatches.

Run python scripts/frida/fill_probe.py for the replacement DLL regression or
add --native build/native/bulanci.exe to test both linked games directly.
Each run uses its own Wine prefix and Xvfb desktop. The RGB565 desktop frame
is saved in build/verify/fill-frame.raw unless --frame specifies another path.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import queue
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
FILLS = dict(zip(("Fill" + shape + str(depth) for shape in ("Column", "Span", "Rect")
                  for depth in (16, 24, 32)),
                 (0x445740, 0x445900, 0x445a70, 0x445bd0, 0x445da0,
                  0x445f10, 0x446060, 0x446250, 0x4463e0), strict=True))
EXTRA = dict(blendInit=0x446550, cast=0x42e9f0, image=0x437290, allocate=0x436f40,
             blit=0x4368d0, color=0x4360f0)


def build(leaf, work, code, functions):
    (work / "blit.obj").write_bytes(code)
    (work / "probe.obj").write_bytes(leaf.compile_unit(HERE / "fill_probe.cpp"))
    exports = ["/export:" + name + "=" + symbol for name, symbol in functions.items()]
    subprocess.run(["wine", str(leaf.MAIN_REPO_ROOT / "tools/msvc8/Bin/link.exe"),
                    "/nologo", "/dll", "/noentry", "/nodefaultlib", "/opt:ref",
                    "/out:fills.dll", "probe.obj", "blit.obj", *exports], cwd=work, check=True)


def linked_sites(leaf, image, linker_map, code, functions):
    import display_loop
    from eh.funcinfo import PEReader
    from native_registration import symbols

    pe = PEReader(image)
    addresses = {name: 0x400000 + rva for name, rva in symbols(image, linker_map).items()}
    # The public wrappers call shared Fill and Paint specializations. Verify
    # every retained method against the source before invoking the linked code.
    for name, _, _ in leaf.coff_symbols(code)[1]:
        if name not in addresses:
            continue
        va = addresses[name]
        _, data = leaf.function(code, va, name, addresses)
        if pe.read(va, len(data), code=True) != data:
            raise ValueError(f"linked fill differs from CDSBlit.cpp at {name}")
    named = {name: (va, functions[name]) for name, va in FILLS.items()}
    return display_loop.addresses(image, linker_map, extra_sites=EXTRA, named_sites=named)


def probe():
    import frida
    import winreg
    sys.path.insert(0, str(HERE))
    from dirty_rects import presented_frame

    work = Path.cwd()
    game = work / "bulanci.exe"
    config = json.loads((work / "options.json").read_text())
    if hashlib.sha256(game.read_bytes()).hexdigest() != config["sha256"]:
        raise ValueError("unexpected executable")
    if not (work / "wine/drive_c/windows").is_dir():
        raise ValueError("missing private Wine prefix")
    with winreg.CreateKey(winreg.HKEY_LOCAL_MACHINE, r"Software\SleepTeam\Bulanci") as key:
        winreg.SetValueEx(key, "Windowed", 0, winreg.REG_DWORD, 1)
    events = queue.Queue()
    pid = frida.spawn([str(game)], cwd=str(work))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda reason, *_: events.put(({"type": reason}, None)))
        # Register the swatch hook first so the shared display probe observes
        # its edits before UnlockSurface, then waits for the real window Blt.
        js = "const config = " + json.dumps(config) + ";\n"
        js += "(function () {\n" + (HERE / "fill_probe.js").read_text() + "\n})();\n"
        js += (HERE / "display_loop.js").read_text()
        script = session.create_script(js)
        script.on("message", lambda event, data: events.put((event, data)))
        script.load()
        frida.resume(pid)
        stats = None
        while True:
            event, pixels = events.get(timeout=90)
            if event["type"] != "send":
                raise RuntimeError(event.get("stack", event))
            state = event["payload"]
            if state.get("event") == "fills":
                stats = state
            if pixels:
                if not stats or len(pixels) != 960000 or state["frame"] != 1:
                    raise RuntimeError("missing fill result or incomplete RGB565 frame")
                actual = presented_frame(work / "Xvfb_screen0", state, pixels)
                if hashlib.sha256(actual).hexdigest() != stats["frame"]:
                    raise ValueError("swatches changed before presentation")
                (work / "frame.raw").write_bytes(actual)
                (work / "stats.json").write_text(json.dumps(stats))
                script.post({"type": "captured"})
                break
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def run(leaf, work, runtime, image, sites, dll=False):
    work.mkdir(exist_ok=True)
    (work / "bulanci.exe").write_bytes(image)
    options = dict(sites=sites, sha256=hashlib.sha256(image).hexdigest(), frames=1, interval=16,
                   fills=list(FILLS), dll=leaf.winpath(work / "fills.dll") if dll else None)
    (work / "options.json").write_text(json.dumps(options))
    env = dict(os.environ, WINEPREFIX=str(work / "wine"), LIBGL_ALWAYS_SOFTWARE="1",
               WINE_D3D_CONFIG="csmt=0")
    env.setdefault("LP_NUM_THREADS", "2")
    try:
        subprocess.run(["xvfb-run", "-a", "-s", "-screen 0 1280x1024x16 -nocursor -fbdir .",
                        "wine", str(runtime / "python.exe"), "-B", leaf.winpath(Path(__file__)),
                        "--probe"], cwd=work, check=True, env=env)
    finally:
        subprocess.run(["wineserver", "-w"], env=env, check=True, timeout=30)
    stats = json.loads((work / "stats.json").read_text())
    results = (work / "cases.raw").read_bytes()
    if stats["cases"] != 1881 or stats["live"] != [4] * 9 or len(results) != 1872 * 1024:
        raise ValueError(f"incomplete fill coverage {stats}")
    if dll and stats["compared"] != len(results) + 960000:
        raise ValueError("incomplete replacement and frame comparison")
    print("replacement" if dll else work.name, json.dumps(stats), flush=True)
    return results, (work / "frame.raw").read_bytes()


def compare(expected, actual):
    for i, (a, b) in enumerate(zip(expected, actual, strict=True)):
        if a == b:
            continue
        offset = next(n for n, pair in enumerate(zip(a, b)) if pair[0] != pair[1])
        if i:
            raise ValueError(f"displayed pixel differs at {offset // 2 % 800}, {offset // 1600}")
        case, byte = divmod(offset, 1024)
        name = list(FILLS)[case // 208]
        raise ValueError(f"{name} case {case % 208}, byte {byte} differs")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, help="compare linked game directly with retail")
    parser.add_argument("--frame", type=Path, default=ROOT / "build/verify/fill-frame.raw")
    args = parser.parse_args()
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf
    import display_loop
    import check_matches

    os.environ.setdefault("WINEDEBUG", "-all")
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    code = leaf.compile_unit(ROOT / "src/bulanci/CDSBlit.cpp")
    functions = {s[1:s.index("@")]: s for s, _, _ in leaf.coff_symbols(code)[1]
                 if s.startswith("?Fill") and "@CDSBlit@@" in s}
    if functions.keys() != FILLS.keys():
        raise ValueError("expected nine CDSBlit fill routines")
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        if args.native:
            image = args.native.read_bytes()
            sites = linked_sites(leaf, image, args.native.with_suffix(".map"), code, functions)
            expected = run(leaf, work / "retail", runtime, leaf.reference_image(), sites[0])
            actual = run(leaf, work / "linked", runtime, image, sites[1])
            compare(expected, actual)
            print("Native SHA-256", hashlib.sha256(image).hexdigest())
        else:
            build(leaf, work, code, functions)
            bindings = {key: value for row in check_matches.submissions().values()
                        for key, value in row["bindings"].items()}
            sites = {key: bindings[name] for key, name in display_loop.DATA.items()}
            actual = run(leaf, work, runtime, leaf.reference_image(),
                         sites | display_loop.SITES | EXTRA | FILLS, dll=True)
        args.frame.parent.mkdir(exist_ok=True, parents=True)
        args.frame.write_bytes(actual[1])
        print(f"1,881 cases, {len(actual[0]):,} guarded bytes and 480,000 displayed pixels agree.")


if __name__ == "__main__":
    if os.name == "nt" and sys.argv[1:] == ["--probe"]:
        probe()
    else:
        main()
