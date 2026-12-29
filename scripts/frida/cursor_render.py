"""Compare VC8 gun cursor and scrollbar drawing with the pinned game under Wine.

Run python scripts/frida/cursor_render.py using the runtime in trace_leaf.sh.
The test uses a disposable executable and a private Xvfb display. Use
--frames DIR to retain selected RGB565 buffers and the cursor positions.

This tests behavior for gun cursor Draw (0x424610), Erase (0x4249b0), scrollbar
Render (0x403530) and the image cursor (0x42b9a0 and 0x42ba90). It grants no
byte-match credit. The native gun cursor runs first on empty images, releases
its trial buffers and compares the game's allocations. The image cursor uses
separate objects to cover allocation and resizing.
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
    "CGunMouse": {
        "00424370": "?Push@CGunMouseCoordQueue@@",
        "004243b0": "?Pop@CGunMouseCoordQueue@@",
        "00424610": "?Draw@CGunMouse@@",
        "004249b0": "?Erase@CGunMouse@@",
    },
    "CScrollBar": {
        "00402e80": "?DrawHorizontalTrack@CScrollBar@@",
        "00402ee0": "?DrawVerticalTrack@CScrollBar@@",
        "00403530": "?Render@CScrollBar@@",
        "00403860": "?HitPart@CScrollBar@@",
    },
    "CDSImageMouse": {
        "0042b9a0": "?Draw@CDSImageMouse@@",
        "0042ba90": "?Erase@CDSImageMouse@@",
    },
}


def methods(obj, selected):
    from eh.coff import parse

    coff = parse(obj)
    for prefix in selected.values():
        symbol, = (s for s in coff.symbols.values() if s.section > 0 and s.name.startswith(prefix))
        section = coff.sections[symbol.section]
        if not section.comdat or symbol.value or not section.data:
            raise ValueError(f"expected a complete method for {prefix}")
        references = [(r.offset, r.type, r.symbol.name) for r in section.relocations]
        yield symbol.name, (section.data, references)


def build_adapter(work):
    import match_leaf as leaf

    # VC8 requires definitions for the video player, stream and class registry
    # even with /opt:ref. Isolate the render path for linking, and verify that
    # its machine code and every relocation agree with the whole game unit.
    objects = []
    for stem, selected in METHODS.items():
        unit = ROOT / f"src/bulanci/{stem}.cpp"
        source = unit.read_text()
        parts = [source.partition("// !FUNC")[0]]
        for va in selected:
            marker = f"// !FUNC 0x{va}"
            body, = re.findall(marker + r" BEGIN(.*?)" + marker + r" END", source, re.S)
            parts.append(body)
        subset = work / unit.name
        subset.write_text("\n".join(parts))
        complete = dict(methods(leaf.compile_unit(unit), selected))
        obj = leaf.compile_unit(subset, inline_level=1)
        for name, result in methods(obj, selected):
            if complete[name] != result:
                raise ValueError(f"test object differs from the game unit for {name}")
        objects.append(stem + ".obj")
        (work / objects[-1]).write_bytes(obj)
    (work / "adapter.obj").write_bytes(leaf.compile_unit(Path(__file__).with_suffix(".cpp")))
    vc = leaf.MAIN_REPO_ROOT / "tools/msvc8"
    subprocess.run(["wine", str(vc / "Bin/link.exe"), "/nologo", "/dll", "/opt:ref",
                    "/libpath:" + leaf.winpath(vc / "Lib"), "/out:cursor_render.dll",
                    *objects, "adapter.obj", "kernel32.lib",
                    leaf.winpath(vc / "PlatformSDK/Lib/User32.Lib")], cwd=work, check=True)


def run_game(work, output):
    import ctypes
    import frida

    exe = work / "bulanci.exe"
    if hashlib.sha256(exe.read_bytes()).hexdigest() != "2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39":
        raise ValueError("unexpected executable")
    config = dict(dll=str(work / "cursor_render.dll"), capture=bool(output), count=60)
    source = Path(__file__).with_suffix(".js").read_text(encoding="utf-8")
    done = threading.Event()
    errors = []
    frames = []

    def observe(event, data):
        if event["type"] != "send":
            errors.append(event.get("stack", str(event)))
            done.set()
            return
        record = event["payload"]
        if data:
            path = output / f"{record['frame']:02}-{record['stage']}.rgb565"
            path.write_bytes(data)
            return
        frames.append(record)
        # Move only the cursor belonging to this disposable, private display.
        index = record["frame"]
        ctypes.windll.user32.SetCursorPos(145 + (index * 15) % 700, 160 + (index * 11) % 460)
        if index == config["count"]:
            done.set()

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
    if len(frames) != config["count"]:
        raise RuntimeError(f"incomplete draw/erase pairs: {len(frames)}")
    positions = {tuple(f["cursor"]) for f in frames}
    delayed = [f for f in frames if f["ready"] and f["target"] != f["cursor"]]
    if len(positions) < 2 or not delayed or all(f["ready"] for f in frames):
        raise RuntimeError("no cursor movement or missing delayed sprite transition")
    allocations = [f["allocations"] for f in frames if f["allocations"]]
    if allocations != [3, 1]:
        raise RuntimeError(f"unexpected first-use allocations: {allocations}")
    bars = [name for f in frames for name in f["bars"]]
    if len(set(bars)) != 16:
        raise RuntimeError(f"incomplete scrollbar coverage: {bars}")
    sprites = [name for f in frames for name in f["sprites"]]
    if len(set(sprites)) != 5:
        raise RuntimeError(f"incomplete image cursor coverage: {sprites}")
    if output:
        (output / "frames.json").write_text(json.dumps(frames, indent=2))
    print(f"{len(frames)} pairs, {len(positions)} positions, {len(delayed)} delayed frames, "
          f"{len(bars)} scrollbar renders, {len(sprites)} image cursor pairs")
    print("All four first-use allocations, draw and erase buffers, dirty rectangles and cursor state agree.")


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
