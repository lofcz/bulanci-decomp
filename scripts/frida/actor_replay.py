"""Replay actor callbacks and shot rendering in a disposable training game.

Run python scripts/frida/actor_replay.py with xdotool, Xvfb and the Wine
runtime described in trace_leaf.sh. Use --frames DIR to retain completed
800x600 RGB565 frames containing visible pistol and shotgun projectiles.
The test exercises the original arena. The candidate records weapon and
collision calls separately and renders shots using the game's own blitter.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile
import threading
import time


ROOT = Path(__file__).resolve().parents[2]
METHODS = {
    "CBulanek": {
        "00417410": "?CopyCollisionRectLocal@CBulanek@@",
        "00417460": "?OffsetCollisionRectByFacing@CBulanek@@",
        "004192b0": "?CheckSlotCollision@CBulanek@@",
        "004194b0": "?CheckSlotMaskCollisions@CBulanek@@",
        "004195f0": "?ClampMoveRectByCollision@CBulanek@@",
        "0041af70": "?StepMovementAndCollision@CBulanek@@",
        "0041fb90": "?CDSView_SetRect@CBulanek@@",
    },
    "CDSRect": {"00433200": "?Union@CDSRect@@"},
    "CWeapon": {"0041fce0": "?FirePistol@CWeapon@@", "0041fdf0": "?FireShotgun@CWeapon@@"},
    "CShot": {"00417b30": "?CShot_ComputePelletRect@CShot@@", "00417bd0": "?Render@CShot@@"},
}


def methods(data, names):
    from eh.coff import parse

    obj = parse(data)
    for prefix in names:
        sym, = (s for s in obj.symbols.values() if s.section > 0 and s.name.startswith(prefix))
        sec = obj.sections[sym.section]
        if not sec.comdat or sym.value or not sec.data:
            raise ValueError(f"expected a complete method for {prefix}")
        # Switch labels are local to the method. VC8 numbers them separately
        # per source unit, so compare their actual offsets in its COMDAT.
        refs = [(r.offset, r.type, r.symbol.value if r.symbol.section == sym.section
                 else r.symbol.name) for r in sec.relocations]
        yield sym.name, (sec.data, refs)


def muzzle_tables(pe):
    header, = struct.unpack_from("<I", pe, 0x3c)
    count, size = struct.unpack_from("<H12xH", pe, header + 6)
    for va in (0x482928, 0x482948):
        for i in range(count):
            length, rva, raw, off = struct.unpack_from("<4I", pe, header + 24 + size + 40*i + 8)
            pos = va - 0x400000 - rva
            if 0 <= pos <= min(length, raw) - 32:
                data = struct.unpack_from("<8i", pe, off + pos)
                rows = ", ".join("{%d, %d}" % pair for pair in zip(data[::2], data[1::2]))
                yield 'extern "C" const int DAT_%08x[4][2] = {%s};' % (va, rows)
                break
        else:
            raise ValueError(f"missing muzzle table {va:#x}")


def build(work):
    import match_leaf as leaf

    # Isolate the methods to link without the rest of the unfinished
    # game. Require their code and every relocation to match the real units.
    for name, targets in METHODS.items():
        unit = ROOT / "src/bulanci" / (name + ".cpp")
        source = unit.read_text()
        parts = [source.partition("// !FUNC")[0]]
        for va in targets:
            marker = "// !FUNC 0x" + va
            part, = re.findall(marker + r" BEGIN(.*?)" + marker + r" END", source, re.S)
            parts.append(part)
        subset = work / unit.name
        subset.write_text("\n".join(parts))
        complete = dict(methods(leaf.compile_unit(unit), targets.values()))
        obj = leaf.compile_unit(subset, inline_level=1)
        if complete != dict(methods(obj, targets.values())):
            raise ValueError(f"test object differs from the game unit for {name}")
        (work / (name + ".obj")).write_bytes(obj)
    (work / "tables.h").write_text("\n".join(muzzle_tables(leaf.reference_image())) + "\n")
    adapter = work / "adapter.cpp"
    adapter.write_text(Path(__file__).with_suffix(".cpp").read_text())
    (work / "adapter.obj").write_bytes(leaf.compile_unit(adapter))
    vc = leaf.MAIN_REPO_ROOT / "tools/msvc8"
    # Redirect only the external constructor in this test DLL, keeping the
    # actual caller and argument passing intact. Never construct a second shot.
    ctor = "??0CShot@@QAE@ABUShotOrigin@CGaming@@PAV2@EEEPBUBulletFrameSet@2@@Z"
    recorder = ctor.replace("CShot", "RecordedShot")
    subprocess.run(["wine", str(vc / "Bin/link.exe"), "/nologo", "/dll", "/opt:ref",
                    "/libpath:" + leaf.winpath(vc / "Lib"), "/out:actor.dll",
                    "CWeapon.obj", "CBulanek.obj", "CShot.obj", "CDSRect.obj", "adapter.obj",
                    "kernel32.lib", f"/alternatename:{ctor}={recorder}"], cwd=work, check=True)


def run_game(work, output):
    import frida

    exe = work / "bulanci.exe"
    if hashlib.sha256(exe.read_bytes()).hexdigest() != "2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39":
        raise ValueError("unexpected executable")
    source = Path(__file__).with_suffix(".js").read_text(encoding="utf-8")
    errors = []
    done = threading.Event()

    def message(event, data):
        if event["type"] != "send":
            errors.append(event.get("stack", str(event)))
            done.set()
        elif event["payload"] == "ready":
            (work / "ready").touch()
        elif event["payload"] == "covered":
            (work / "covered").touch()
        elif data and output:
            (output / (event["payload"] + ".rgb565")).write_bytes(data)

    pid = frida.spawn([str(exe)], cwd=str(work))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda *_: done.set())
        script = session.create_script(source.replace("DLL_FILE", json.dumps(str(work / "actor.dll"))))
        script.on("message", message)
        script.load()
        frida.resume(pid)
        for _ in range(500):
            if (work / "done").exists() or done.wait(0.1):
                break
        if errors:
            raise RuntimeError(errors[0])
        if done.is_set() or not (work / "done").exists():
            raise RuntimeError("game exited or timed out")
        results = script.exports_sync.results()
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass
    if not all(results.values()):
        raise RuntimeError(f"incomplete gameplay coverage {results}")
    print(json.dumps(results))


def drive(work, runtime, output):
    import match_leaf as leaf

    # xdotool runs only inside this test's Xvfb display. The first three
    # clicks choose single-player training, continue, and start the level.
    def key(name):
        subprocess.run(["xdotool", "keydown", name], check=True)
        time.sleep(0.22)
        subprocess.run(["xdotool", "keyup", name], check=True)
        time.sleep(0.4)

    command = ["wine", str(runtime / "python.exe"), leaf.winpath(Path(__file__)),
               "--game", leaf.winpath(work)]
    if output:
        command.append(leaf.winpath(output))
    with subprocess.Popen(command) as child:
        try:
            for _ in range(550):
                if (work / "ready").exists() or child.poll() is not None:
                    break
                time.sleep(0.1)
            if not (work / "ready").exists():
                raise RuntimeError("training menu unavailable")
            time.sleep(0.8)
            for x, y in ((527, 410), (544, 741), (544, 741)):
                subprocess.run(["xdotool", "mousemove", str(x), str(y)], check=True)
                time.sleep(0.22)
                subprocess.run(["xdotool", "mousedown", "1"], check=True)
                time.sleep(0.14)
                subprocess.run(["xdotool", "mouseup", "1"], check=True)
                time.sleep(0.6)
            time.sleep(8)
            pattern = ("Right", "space", "space", "Left", "space", "space", "Up",
                       "space", "Down", "space", "Right", "space")
            for name in pattern * 2:
                if child.poll() is not None or (work / "covered").exists():
                    break
                key(name)
        finally:
            (work / "done").touch()
        if child.wait():
            raise RuntimeError("actor replay failed")


def main():
    if sys.argv[1:2] == ["--game"]:
        run_game(Path(sys.argv[2]), Path(sys.argv[3]) if len(sys.argv) > 3 else None)
        return
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frames", type=Path)
    parser.add_argument("--display", type=Path, help=argparse.SUPPRESS)
    args = parser.parse_args()
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf

    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    if args.display:
        drive(args.display, runtime, args.frames)
        return
    os.environ.setdefault("WINEDEBUG", "-all")
    env = dict(os.environ, WINEPREFIX=str(runtime / "wine"), LIBGL_ALWAYS_SOFTWARE="1")
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "bulanci.exe").write_bytes(leaf.reference_image())
        build(work)
        command = ["flock", "-o", str(runtime / "trace.lock"), "xvfb-run", "-a", "-s",
                   "-screen 0 1280x1024x16", sys.executable, __file__, "--display", tmp]
        if args.frames:
            args.frames.mkdir(parents=True, exist_ok=True)
            command.extend(["--frames", str(args.frames.resolve())])
        subprocess.run(command, env=env, check=True)


if __name__ == "__main__":
    main()
