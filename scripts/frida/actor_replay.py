"""Replay actor callbacks and shot rendering in a disposable training game.

Run python scripts/frida/actor_replay.py with xdotool, Xvfb and the Wine
runtime described in trace_leaf.sh. Use --frames DIR to retain completed
800x600 RGB565 frames containing visible pistol and shotgun projectiles.
The test exercises the original arena. The candidate records weapon and
collision calls separately and renders shots using the game's own blitter.

Use --native build/native/bulanci.exe to compare the linked player with
retail, including the actual displayed frames at the arena boundaries.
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
        "00404730": "?Overlaps@CDSRect@@",
        "00418300": "?SpatialQuery@CGaming@@",
        "004195f0": "?ClampMoveRectByCollision@CBulanek@@",
        "0041af70": "?StepMovementAndCollision@CBulanek@@",
        "0041fb90": "?CDSView_SetRect@CBulanek@@",
    },
    "CDSChain": {"0042f7c0": "?GetFirst@CDSChain@@", "0042f920": "?GetNext@CDSChain@@"},
    "CDSRect": {"00433200": "?Union@CDSRect@@", "00433280": "?Intersect@CDSRect@@"},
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


def build(work):
    import match_leaf as leaf

    # Keep the query and overlap helpers alongside movement as in the
    # game. Require code and relocations to match the complete units.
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
                    *(name + ".obj" for name in METHODS), "adapter.obj",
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


def verify_movement(work):
    import display_loop

    walls, directions, offsets = set(), set(), set()
    visible = 0
    for frame in display_loop.timeline(work):
        if "gameplay" not in frame:
            continue
        game = frame["gameplay"]
        pose, step = game["pose"], game["step"]
        if pose["frame"] != frame["frame"] or pose["steps"] != game["steps"]:
            continue
        if (step["bounds"] != game["bounds"] or step["offsets"] != pose["offsets"] or
                step["facing"] != pose["facing"]):
            raise ValueError(f"actor moved between collision and draw at frame {frame['frame']}")
        # Ignore pixels painted over by the other views or the cursor. Only
        # count frames where both layers reached the actual Xvfb desktop.
        pixels = (work / display_loop.frame_name(frame)).read_bytes()
        layers = {part for part, x, y, color in pose["samples"]
                  if struct.unpack_from("<H", pixels, 2 * (y * 800 + x))[0] == color}
        if layers != {"weapon", "body"}:
            continue
        visible += 1
        offsets.add(tuple(pose["offsets"][2:]))
        edge = (0, 2, 1, 3)[step["facing"]]
        sign = -1 if edge < 2 else 1
        if sign * step["delta"][edge % 2] > 0:
            directions.add(step["facing"])
        limit = step["arena"][edge]
        if step["hitbox"][edge] == limit and sign * (step["proposed"][edge] - limit) > 0:
            walls.add(edge)
    if {edge % 2 for edge in walls} != {0, 1} or directions != {0, 1, 2, 3} or len(offsets) < 2:
        raise ValueError(f"incomplete movement coverage {walls=} {directions=} {offsets=}")
    print(f"{visible} displayed player and weapon frames, {len(walls)} arena edges, "
          f"{len(offsets)} weapon offsets.")


def linked_game(path, output, runtime):
    import check_matches
    import display_loop
    import match_leaf as leaf
    import native_registration
    from eh.funcinfo import PEReader

    image = path.read_bytes()
    linker_map = path.with_suffix(".map")
    pe = PEReader(image)
    rows = check_matches.submissions()
    symbols = {name: 0x400000 + rva
               for name, rva in native_registration.symbols(image, linker_map).items()}
    obj = leaf.compile_unit(ROOT / "src/bulanci/CBulanek.cpp")
    # Relocate the same freshly compiled methods to both executable layouts.
    for marker in METHODS["CBulanek"]:
        va = int(marker, 16)
        row = rows[va]
        name = row["symbol"]
        _, reference = leaf.function(obj, va, name, row["bindings"])
        if reference != leaf.original(va, row["size"]):
            raise ValueError(f"{name} differs from retail at {va:#x}")
        linked = symbols[name]
        _, code = leaf.function(obj, linked, name, symbols)
        if pe.read(linked, len(code), code=True) != code:
            raise ValueError(f"linked {name} differs from the current CBulanek unit")
    sites = display_loop.addresses(image, linker_map, True, extra_sites={
        "step": 0x41af70, "clamp": 0x4195f0, "blit": 0x4368d0})
    # Move into the right edge, back away and fire, repeat at the top.
    options = dict(training=True, actor=True, interval=16, frames=144,
                   scanCodes=[0xcd, 0xcb, 0x39, 0xc8, 0xc8, 0xd0, 0x39])
    display_loop.run_pair(image, sites, runtime, output, options)
    verify_movement(output / "native")


def main():
    if sys.argv[1:2] == ["--game"]:
        run_game(Path(sys.argv[2]), Path(sys.argv[3]) if len(sys.argv) > 3 else None)
        return
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frames", type=Path)
    parser.add_argument("--native", type=Path, help="run the linked movement and collision replay")
    parser.add_argument("--display", type=Path, help=argparse.SUPPRESS)
    args = parser.parse_args()
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf

    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    if args.native:
        linked_game(args.native, args.frames or ROOT / "build/verify/movement", runtime)
        return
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
