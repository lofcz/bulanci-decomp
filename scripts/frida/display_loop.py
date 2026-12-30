"""Compare the retail and standalone VC8 frame loops on a private Xvfb desktop.

Run python scripts/frida/display_loop.py after building 1.80, or set
BULANCI_RELEASE=1.82 to compare the 1.82 link and reference.
The default test follows the menu and cursor. Add --training to start a local
training round and play through movement and shooting with DirectInput.
Both programs run with a common clock, input sequence and desktop. Captures
are saved under build/verify/display or build/verify/training.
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
    "menu": "??_7CMenu@@6BCDSObject@@@", "window": "?mainWindow@CDSApp@@0PAUHWND__@@A",
    "root": "?dsApp@@3PAVCDSApp@@A", "time": "?elapsedMilliseconds@CDSApp@@0IA",
    "modal": "?modalView@CDSView@@1PAV1@A", "mouse": "?mouseOverView@CDSView@@1PAV1@A", "blend": "?alphaBlendTable@CDSRasterBlit@@3PAFA",
    "timers": "?updatedItems@IDSUpdated@@0PAVCDSCollection@@A", "timerCount": "?updateClientCount@IDSUpdated@@0IA", "resources": "?registeredResourceCount@CDSApp@@0IA",
    "clockApi": "__imp__timeGetTime@0", "dateApi": "__imp__GetLocalTime@4",
}
TRAINING_SITES = {
    "menuExit": 0x425340,
    "start": 0x40c650, "world": 0x41ff90, "player": 0x417640, "action": 0x420910,
    "bullet": 0x417bd0, "primary": 0x4208c0, "keyboard": 0x4121d0, "poll": 0x412160,
    "connect": 0x43b620, "edge": 0x4121a0, "dispatch": 0x4209b0,
}


def parse_build_args(parser, scene=None):
    sys.path.insert(0, str(ROOT / "scripts"))
    import release

    parser.add_argument("--native", type=Path, default=ROOT / ("build/native" + release.SUFFIX) / "bulanci.exe")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if args.output is None:
        name = scene or ("training" if args.training else "display")
        args.output = ROOT / "build/verify" / (name + release.SUFFIX)
    return args


def addresses(native, linker_map, training=False, extra_sites=None, named_sites=None):
    from eh.funcinfo import PEReader
    import match_leaf as leaf
    import release

    manifest = ROOT / "config/bulanci/matches.jsonl"
    rows = {int(row["va"], 16): row for row in map(json.loads, manifest.read_text().splitlines())}
    original = {key: value for row in rows.values() for key, value in row["bindings"].items()}
    sites, data = SITES.copy(), DATA.copy()
    if training:
        sites.update(TRAINING_SITES)
        data["lobby"] = "??0CStartGame2@@QAE@PAVCGame@@@Z"
    if extra_sites:
        sites.update(extra_sites)
    reference = dict(sites, **{key: original[symbol] for key, symbol in data.items()})
    symbols = dict(data, **{key: rows[va]["symbol"] for key, va in sites.items()})
    # Compare in-progress functions without entering them in the match ledger.
    for key, (va, symbol) in (named_sites or {}).items():
        if key in symbols:
            raise ValueError(f"duplicate probe site {key}")
        reference[key] = va
        symbols[key] = symbol
    reference = {key: release.address(va) for key, va in reference.items()}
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


def frame_name(state):
    scene = "training" if "gameplay" in state else "menu"
    return f"{scene}-{state['frame']:02}.raw"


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
        if options.get("network"):
            js += "\n" + (HERE / "display_network.js").read_text()
        elif options["training"] and not options.get("previews"):
            js += "\n" + (HERE / "display_training.js").read_text()
            if options.get("weapons"):
                js += "\n" + (HERE / "display_weapons.js").read_text()
        if (work / "probe.js").is_file():
            js += "\n" + (work / "probe.js").read_text()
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
            if options.get("steelWorks") and state.get("event") == "levelAction":
                script.exports_sync.action(state["name"])
                script.post({"type": "acted"})
                continue
            if options.get("network") and state.get("event") == "loading":
                script.exports_sync.join()
                script.post({"type": "joined"})
            if options.get("network") and state.get("event") == "deliver":
                script.exports_sync.packet(state["data"])
                script.post({"type": "delivered"})
                continue
            if "failure" in state:
                raise RuntimeError(state["failure"])
            if pixels:
                try:
                    displayed = presented_frame(work / "Xvfb_screen0", state, pixels)
                except RuntimeError:
                    (work / "backbuffer.raw").write_bytes(pixels)
                    (work / "desktop.raw").write_bytes((work / "Xvfb_screen0").read_bytes())
                    (work / "mismatch.json").write_text(json.dumps(state, indent=2))
                    raise
                state["sha256"] = hashlib.sha256(displayed).hexdigest()
                (work / frame_name(state)).write_bytes(displayed)
                # DirectDraw may suppress a second present within the same
                # refresh interval. Pace the desktop as well as the game clock.
                time.sleep(options.get("presentInterval", options["interval"]) / 1000)
                script.post({"type": "captured"})
            data.append(state)
            checkpoint = not pixels or state["frame"] % 24 == 0
            if options.get("previews"):
                checkpoint = state.get("event") == "finished" or (pixels and state["frame"] % 24 == 0)
            if checkpoint:
                (work / "trace.json").write_text(json.dumps(data, indent=2))
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def timeline(work):
    # Leaving the lobby waits for the audio device. Keep absolute timestamps in
    # the trace, and compare the entire round relative to the world constructor.
    clock = None
    rows = json.loads((work / "trace.json").read_text())
    for row in rows:
        if "sha256" in row and not ((row["pending"] or row["dirty"]) and row["presented"]):
            raise ValueError(f"frame {row['frame']} has no corresponding redraw")
        if row.get("event") == "world":
            clock = {key: row[key] for key in ("tick", "body", "renders", "locks")}
        if clock:
            for key, origin in clock.items():
                if key in row:
                    row[key] -= origin
    return rows


def compare(reference, candidate, options):
    a, b = timeline(reference), timeline(candidate)
    for index, (expected, actual) in enumerate(zip(a, b)):
        if "sha256" in expected and "sha256" in actual:
            name = frame_name(expected)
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
        raise ValueError("incomplete or static frame replay")
    if options.get("steelWorks"):
        from network_replay import verify_steel_works
        verify_steel_works(a, reference)
    elif options.get("network"):
        from network_replay import verify_packets
        verify_packets(a, reference)
    elif options.get("previews"):
        from map_previews import verify_previews
        verify_previews(a, options["previews"])
    elif options["training"]:
        stats = frames[-1]["gameplay"]
        if (not all(stats[key] for key in ("pressed", "held", "released")) or
                stats["queries"] != 6 * stats["polls"] or
                stats["dispatched"] != stats["pressed"] + stats["released"]):
            raise ValueError(f"incomplete keyboard transition coverage {stats}")
        if not all(stats[key] for key in ("polls", "action", "primary", "player", "bullet")):
            raise ValueError(f"missing player input or visible projectile coverage {stats}")
        if len({tuple(f["gameplay"]["bounds"]) for f in frames}) < 2:
            raise ValueError("the player did not move")
        print(f"Training round ended with {stats}")
    elif [frame["cursor"] for frame in frames[1:]] != options["positions"]:
        raise ValueError("a scripted mouse move did not reach the next frame")
    # Check absolute clocks. The trace used for comparing builds resets at
    # the world constructor, between lobby and gameplay frames.
    recorded = [row for row in json.loads((reference / "trace.json").read_text()) if "sha256" in row]
    for left, right in zip(recorded, recorded[1:]):
        # A static game frame can skip presentation entirely.
        steps = right["body"] - left["body"]
        if steps < 1 or right["tick"] - left["tick"] != options["interval"] * steps:
            raise ValueError("the clock did not advance one step per frame body")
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
    parser.add_argument("--training", action="store_true", help="play an offline training round")
    args = parse_build_args(parser)
    native = args.native.read_bytes()
    sites = addresses(native, args.native.with_suffix(".map"), args.training)
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    options = {"training": args.training, "interval": 16}
    if args.training:
        options["frames"] = 144
    else:
        positions = [[step * 25, step * 13] for step in range(1, 24)]
        options.update(frames=len(positions) + 1, positions=positions)
    run_pair(native, sites, runtime, args.output, options)


def run_pair(native, sites, runtime, output, options, probe=None, *, packs=()):
    import match_leaf as leaf

    with tempfile.TemporaryDirectory() as tmp:
        for label, image, mapping in zip(("reference", "native"), (leaf.reference_image(), native), sites):
            print(f"Starting {label}", flush=True)
            work = Path(tmp) / label
            work.mkdir()
            (work / "bulanci.exe").write_bytes(image)
            for pack in packs:
                if pack.suffix.lower() != ".eap":
                    raise ValueError(f"expected a level pack, got {pack}")
                (work / pack.name).symlink_to(pack.resolve(strict=True))
            if probe is not None:
                shutil.copyfile(probe, work / "probe.js")
            settings = dict(options, sites=mapping, sha256=hashlib.sha256(image).hexdigest())
            (work / "options.json").write_text(json.dumps(settings))
            # The probe pauses the game at Blt return. Run Wine's graphics
            # commands on that thread so a queued blit cannot lag the capture.
            env = dict(os.environ, WINEPREFIX=str(work / "wine"), WINEDEBUG="-all",
                       LIBGL_ALWAYS_SOFTWARE="1", WINE_D3D_CONFIG="csmt=0")
            env.setdefault("LP_NUM_THREADS", "2")
            try:
                subprocess.run(["xvfb-run", "-a", "-s",
                                "-screen 0 1280x1024x16 -nocursor -fbdir .", "wine", str(runtime / "python.exe"),
                                "-B", leaf.winpath(Path(__file__)), "--probe"], cwd=work, check=True, env=env)
            finally:
                subprocess.run(["wineserver", "-w"], env=env, check=True, timeout=30)
                destination = output / label
                destination.mkdir(parents=True, exist_ok=True)
                for path in [*work.glob("*.json"), *work.glob("*.raw")]:
                    shutil.copyfile(path, destination / path.name)
        compare(Path(tmp) / "reference", Path(tmp) / "native", options)


if __name__ == "__main__":
    main()
