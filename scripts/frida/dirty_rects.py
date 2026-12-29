"""Replay dirty rectangle operations and compare displayed 16-bit menu frames.

Run python scripts/frida/dirty_rects.py with the windowed Wine runtime described
in trace_leaf.sh. The test uses a private display and a temporary copy of the
pinned executable. It saves the last displayed frame in build/verify/dirty-frame.raw.
Behavioral matches do not confer byte-match credit.
"""

import hashlib
import json
import os
from pathlib import Path
import queue
import re
import struct
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
FRAME_COUNT = 24
APP_METHODS = {
    "42a040": "?Construct@DirtyRectList@CDSApp@@",
    "42a070": "?Find@DirtyRectList@CDSApp@@",
    "42a130": "?Move@DirtyRectList@CDSApp@@",
    "42a910": "?Resize@DirtyRectList@CDSApp@@",
    "42a980": "?EnsureCapacity@DirtyRectList@CDSApp@@",
    "42ac20": "?InsertAt@DirtyRectList@CDSApp@@",
    "42ae50": "?Insert@DirtyRectList@CDSApp@@",
    "429880": "?Area@CDSRect@@",
    "42b5a0": "?MergeDirtyRect@CDSApp@@",
}


def build(leaf, work):
    from cursor_render import methods

    # Keep unrelated static initializers and DirectDraw imports out of the
    # DLL. Check all nine COMDATs and their relocations against the full TU.
    path = ROOT / "src/bulanci/CDSApp.cpp"
    import source_index
    parts = [path.read_text().split("const wchar_t* CDSApp::windowedValueName")[0]]
    bodies = source_index.bodies(path)
    for va in APP_METHODS:
        if va != "429880":
            body, = bodies[int(va, 16)]
            parts.append(body)
    test = work / path.name
    test.write_text("\n".join(parts))
    obj = leaf.compile_unit(test, inline_level=1)
    complete = dict(methods(leaf.compile_unit(path), APP_METHODS))
    if dict(methods(obj, APP_METHODS)) != complete:
        raise ValueError("dirty rectangle probe differs from the full game unit")
    (work / "app.obj").write_bytes(obj)
    (work / "rect.obj").write_bytes(leaf.compile_unit(ROOT / "src/bulanci/CDSRect.cpp"))
    (work / "adapter.obj").write_bytes(leaf.compile_unit(HERE / "dirty_rects.cpp"))
    exports = []
    for name, va in [("Move", "42a130"), ("Resize", "42a910"), ("Coalesce", "42b5a0")]:
        symbol, = (s for s in complete if s.startswith(APP_METHODS[va]))
        exports.append(f"/export:{name}={symbol}")
    vc = leaf.MAIN_REPO_ROOT / "tools/msvc8"
    subprocess.run(["wine", str(vc / "Bin/link.exe"), "/nologo", "/dll", "/opt:ref",
                    "/libpath:" + leaf.winpath(vc / "Lib"),
                    "/libpath:" + leaf.winpath(vc / "PlatformSDK/Lib"), "/out:dirty_rects.dll",
                    "app.obj", "rect.obj", "adapter.obj", "kernel32.lib", *exports],
                   cwd=work, check=True)


def presented_frame(display, state, rendered):
    # Xvfb's -fbdir stores the actual desktop as an XWD file. Wine's GetDC
    # does not see the DirectDraw swap chain on this display.
    screen = display.read_bytes()
    header = struct.unpack_from(">25I", screen)
    if (header[1:4] != (7, 2, 16) or header[7] != 0 or header[11] != 16
            or header[14:17] != (0xf800, 0x7e0, 0x1f)):
        raise ValueError("expected an RGB565 XWD display")
    x, y = state["x"], state["y"]
    if x < 0 or y < 0 or x + 800 > header[4] or y + 600 > header[5]:
        raise ValueError("part of the menu is outside the visible desktop")
    pitch = header[12]
    start = header[0] + header[19] * 12 + y * pitch + x * 2
    # The window is held at the end of Blt. Allow the X server to finish
    # the pending display update while the game's pixels are unchanged.
    deadline = time.monotonic() + 5
    while True:
        rows = range(start, start + 600 * pitch, pitch)
        actual = b"".join(screen[i:i + 1600] for i in rows)
        if len(actual) != len(rendered):
            raise RuntimeError("truncated desktop capture")
        if actual == rendered:
            return actual
        if time.monotonic() >= deadline:
            offset = next(i for i, (a, b) in enumerate(zip(actual, rendered)) if a != b)
            raise RuntimeError(f"frame {state['frame']} differs at pixel {offset // 2 % 800}, {offset // 1600}")
        time.sleep(0.01)
        screen = display.read_bytes()


def probe():
    import ctypes
    import frida

    game = Path.cwd() / "bulanci.exe"
    if hashlib.sha256(game.read_bytes()).hexdigest() != "2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39":
        raise ValueError("wrong reference build")
    events = queue.Queue()
    pid = frida.spawn([str(game)], cwd=str(game.parent))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda reason, *_: events.put(({"type": reason}, None)))
        dll = json.dumps(str(game.with_name("dirty_rects.dll")))
        js = (HERE / "dirty_rects.js").read_text()
        script = session.create_script(f"const dllPath = {dll}, frames = {FRAME_COUNT};\n" + js)
        script.on("message", lambda event, data: events.put((event, data)))
        script.load()
        frida.resume(pid)
        for frame in range(1, FRAME_COUNT + 1):
            event, pixels = events.get(timeout=60)
            if event["type"] != "send":
                raise RuntimeError(event.get("stack", event))
            state = event["payload"]
            if state["frame"] != frame:
                raise RuntimeError(f"skipped frame {frame}")
            if not pixels or len(pixels) != 800 * 600 * 2:
                raise RuntimeError("incomplete RGB565 menu frame")
            displayed = presented_frame(game.parent / "Xvfb_screen0", state, pixels)
            ctypes.windll.user32.SetCursorPos(state["x"] + frame * 25, state["y"] + frame * 13)
            script.post({"type": "captured"})
        (game.parent / "frame.raw").write_bytes(displayed)
        print(json.dumps(state), flush=True)
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def main():
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf

    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    os.environ.setdefault("WINEDEBUG", "-all")
    env = dict(os.environ, WINEPREFIX=str(runtime / "wine"), LIBGL_ALWAYS_SOFTWARE="1")
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        build(leaf, work)
        (work / "bulanci.exe").write_bytes(leaf.reference_image())
        subprocess.run(["flock", "-o", str(runtime / "trace.lock"), "xvfb-run", "-a", "-s",
                        "-screen 0 1280x1024x16 -nocursor -fbdir .", "wine", str(runtime / "python.exe"), "-B",
                        leaf.winpath(Path(__file__)), "--probe"], cwd=work, check=True, env=env)
        output = ROOT / "build/verify/dirty-frame.raw"
        output.parent.mkdir(exist_ok=True, parents=True)
        output.write_bytes((work / "frame.raw").read_bytes())


if __name__ == "__main__":
    if os.name == "nt" and sys.argv[1:] == ["--probe"]:
        probe()
    else:
        main()
