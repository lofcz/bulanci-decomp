"""Compare the retail and standalone VC8 frame loops on a private Xvfb desktop.

Run python scripts/frida/display_loop.py after python scripts/build_game.py.
Both programs run unmodified game code with a common clock, input and desktop.
The comparison covers each displayed pixel, the two rectangle lists, surface
locking and teardown. Captures are saved under build/verify/display.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import queue
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SITES = {
    "main": 0x42aa60, "body": 0x42bda0, "render": 0x42bc00, "flush": 0x42bae0,
    "lock": 0x4298d0, "unlock": 0x429930, "release": 0x429960,
    "destroy": 0x429bb0, "menuDtor": 0x424e70, "gameDtor": 0x4028d0,
    "appDtor": 0x42b3d0, "init": 0x42e770, "update": 0x42e790,
    "date": 0x42e8b0, "blitResult": 0x42a550,
}
DATA = {
    "menu": "??_7CMenu@@6BCDSObject@@@", "window": "_DAT_004b3b1c",
    "root": "_DAT_004b3b88", "time": "_DAT_004b3bd8",
    "modal": "_DAT_004b3b8c", "mouse": "_DAT_004b3b90", "blend": "_DAT_004b84f8",
    "timers": "_DAT_004b7be8", "timerCount": "_DAT_004b7bec", "resources": "_DAT_004b7bf8",
    "clockApi": "__imp__timeGetTime@0", "dateApi": "__imp__GetLocalTime@4",
}


def addresses(native, linker_map):
    from eh.funcinfo import PEReader
    import match_leaf as leaf

    manifest = ROOT / "config/bulanci/matches.jsonl"
    rows = {int(row["va"], 16): row for row in map(json.loads, manifest.read_text().splitlines())}
    original = {key: value for row in rows.values() for key, value in row["bindings"].items()}
    reference = dict(SITES, **{key: original[symbol] for key, symbol in DATA.items()})
    symbols = dict(DATA, **{key: rows[va]["symbol"] for key, va in SITES.items()})
    table = linker_map.read_text(encoding="latin1")
    pe_header, = struct.unpack_from("<I", native, 60)
    timestamp, = struct.unpack_from("<I", native, pe_header + 8)
    stamp = re.search(r"Timestamp is ([0-9a-fA-F]+)", table)
    if not stamp or int(stamp[1], 16) != timestamp:
        raise ValueError("the linker map and executable have different timestamps")
    mapped = {}
    for line in table.splitlines():
        fields = line.split()
        if len(fields) >= 4 and fields[1] in symbols.values():
            mapped[fields[1]] = int(fields[2], 16)
    candidate = {key: mapped[symbol] for key, symbol in symbols.items()}
    # Check the instructions surrounding interior probe sites in the linked image.
    pe = PEReader(native)
    for key, offset, length in (("init", 0, 2), ("update", 0, 2),
                                ("date", 9, 2), ("flush", 0x80, 4),
                                ("render", 0x10a, 4)):
        if pe.read(candidate[key] + offset, length, code=True) != leaf.original(reference[key] + offset, length):
            raise ValueError(f"executable and linker map disagree at {key} + {offset:#x}")
    return reference, candidate


def run_process(work):
    import frida
    import winreg

    sys.path.insert(0, str(HERE))
    from dirty_rects import presented_frame

    game = work / "bulanci.exe"
    options = json.loads((work / "options.json").read_text())
    if hashlib.sha256(game.read_bytes()).hexdigest() != options["sha256"]:
        raise ValueError("unexpected executable")
    # Each run gets a fresh Wine registry. Neither side reads the other's
    # saved profile or alters the operator's Windowed setting.
    if not (work / "wine" / "drive_c" / "windows").is_dir():
        raise ValueError("missing private Wine prefix")
    with winreg.CreateKey(winreg.HKEY_LOCAL_MACHINE, r"Software\SleepTeam\Bulanci") as key:
        winreg.SetValueEx(key, "Windowed", 0, winreg.REG_DWORD, 1)
    events = queue.Queue()
    pid = frida.spawn([str(game)], cwd=str(work))
    data = []
    try:
        session = frida.attach(pid)
        session.on("detached", lambda reason, *_: events.put(({"type": reason}, None)))
        js = (HERE / "display_loop.js").read_text()
        script = session.create_script(f"const config = {json.dumps(options)};\n" + js)
        script.on("message", lambda event, pixels: events.put((event, pixels)))
        script.load()
        frida.resume(pid)
        while True:
            event, pixels = events.get(timeout=60)
            if event["type"] == "process-terminated":
                break
            if event["type"] != "send":
                raise RuntimeError(event.get("stack", event))
            state = event["payload"]
            if pixels:
                try:
                    displayed = presented_frame(work / "Xvfb_screen0", state, pixels)
                except RuntimeError:
                    (work / "backbuffer.raw").write_bytes(pixels)
                    (work / "desktop.raw").write_bytes((work / "Xvfb_screen0").read_bytes())
                    (work / "mismatch.json").write_text(json.dumps(state, indent=2))
                    raise
                state["sha256"] = hashlib.sha256(displayed).hexdigest()
                (work / f"menu-{state['frame']:02}.raw").write_bytes(displayed)
                # DirectDraw may suppress a second present within the same
                # refresh interval. Pace the desktop as well as the game clock.
                time.sleep(options["interval"] / 1000)
                script.post({"type": "captured"})
            data.append(state)
            (work / "trace.json").write_text(json.dumps(data, indent=2))
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def compare(reference, candidate, options):
    a = json.loads((reference / "trace.json").read_text())
    b = json.loads((candidate / "trace.json").read_text())
    for index, (expected, actual) in enumerate(zip(a, b)):
        if "sha256" in expected and "sha256" in actual:
            name = f"menu-{expected['frame']:02}.raw"
            original = (reference / name).read_bytes()
            rebuilt = (candidate / name).read_bytes()
            if len(original) != 960000 or len(rebuilt) != 960000:
                raise ValueError(f"{name} incomplete RGB565 capture")
            if original != rebuilt:
                offset = next(i for i, (x, y) in enumerate(zip(original, rebuilt)) if x != y)
                raise ValueError(f"{name} first changed pixel at {offset // 2 % 800}, {offset // 1600}")
        if expected != actual:
            differences = {k: (expected.get(k), actual.get(k)) for k in expected.keys() | actual.keys()
                           if expected.get(k) != actual.get(k)}
            raise ValueError(f"trace record {index} differs {differences}")
    if len(a) != len(b):
        raise ValueError(f"trace length differs {len(a)} vs {len(b)}")
    frames = [state for state in a if "sha256" in state]
    count = options["frames"]
    if len(frames) != count or len({f["sha256"] for f in frames}) < 2:
        raise ValueError("incomplete or static menu replay")
    if [frame["cursor"] for frame in frames[1:]] != options["positions"]:
        raise ValueError("a scripted mouse move did not reach the next frame")
    if any(right["tick"] - left["tick"] != options["interval"]
           for left, right in zip(frames, frames[1:])):
        raise ValueError("the clock did not advance one step per frame")
    events = {state.get("event") for state in a}
    if not {"started", "menuDtor", "destroy", "release", "gameDtor", "appDtor"} <= events:
        raise ValueError("missing startup or teardown events")
    if not any(state.get("attached") for state in a):
        raise ValueError("no allocated surface was released")
    if a[-1].get("event") != "finished" or not a[-1]["released"] or a[-1]["result"]:
        raise ValueError("application state was not released")
    print(f"{count} frames, {count * 800 * 600:,} displayed pixels and lifetime records agree.")


def main():
    if os.name == "nt" and sys.argv[1:] == ["--probe"]:
        run_process(Path.cwd())
        return
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, default=ROOT / "build/native/bulanci.exe")
    parser.add_argument("--output", type=Path, default=ROOT / "build/verify/display")
    args = parser.parse_args()
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf

    native = args.native.read_bytes()
    sites = addresses(native, args.native.with_suffix(".map"))
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    positions = [[step * 25, step * 13] for step in range(1, 24)]
    options = {"frames": len(positions) + 1, "interval": 16, "positions": positions}
    with tempfile.TemporaryDirectory() as tmp:
        for label, image, mapping in zip(("reference", "native"), (leaf.reference_image(), native), sites):
            print(f"Starting {label}", flush=True)
            work = Path(tmp) / label
            work.mkdir()
            (work / "bulanci.exe").write_bytes(image)
            settings = dict(options, sites=mapping, sha256=hashlib.sha256(image).hexdigest())
            (work / "options.json").write_text(json.dumps(settings))
            env = dict(os.environ, WINEPREFIX=str(work / "wine"), WINEDEBUG="-all",
                       LIBGL_ALWAYS_SOFTWARE="1")
            try:
                subprocess.run(["xvfb-run", "-a", "-s",
                                "-screen 0 1280x1024x16 -nocursor -fbdir .", "wine", str(runtime / "python.exe"),
                                "-B", leaf.winpath(Path(__file__)), "--probe"], cwd=work, check=True, env=env)
            finally:
                subprocess.run(["wineserver", "-w"], env=env, check=True, timeout=30)
                destination = args.output / label
                destination.mkdir(parents=True, exist_ok=True)
                for path in [*work.glob("*.json"), *work.glob("*.raw")]:
                    shutil.copyfile(path, destination / path.name)
        compare(Path(tmp) / "reference", Path(tmp) / "native", options)


if __name__ == "__main__":
    main()
