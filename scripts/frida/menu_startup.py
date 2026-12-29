"""Check Ctrl+Enter leaves the preview open, Escape cancels, and OK persists.

Run python scripts/frida/menu_startup.py [--build-dir DIR] after build_game.py.
Add --multiplayer to check player limits and join mode before opening a
three-player local lobby. Use --bindings for three keyboard dialogs with
localized names, scan-code names and unassigned keys in a private Config.
Requires the trace_leaf.sh runtime, Xvfb, xdotool and ImageMagick. No external
level packs are loaded. Both games receive identical settings and identical
clock inputs for the random seed, day/night selection and animation timers.
"""

import argparse
import ctypes
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time


ROOT = Path(__file__).resolve().parents[2]
STAGES = {
    "WinMain": 0x402680, "AppMain": 0x42AA60, "factory": 0x402A90,
    "constructor": 0x4026F0, "config": 0x40A440, "create": 0x402B20,
    "preload": 0x402180, "pack": 0x401D80, "run": 0x429D60,
    "splash": 0x40FE30, "menu": 0x4265E0, "start": 0x40C650,
    "lobby": 0x4104F0, "setup": 0x40E290, "keyboard": 0x429CC0, "balance": 0x40E590,
}
KEY_PROFILES = {
    "localized": ([0xcb, 0xcd, 0xc8, 0xd0, 0x39, 0x4f],
                  ["šipka vlevo", "šipka vpravo", "šipka nahoru", "šipka dolů", "mezerník", "Num 1"]),
    "named": ([0x4b, 0x4d, 0x48, 0x4c, 0x52, 0x2e], ["Num4", "Num6", "Num8", "Num5", "Num0", "C"]),
    "unassigned": ([0, 0x4d, 0x54, 0x4c, 0x52, 0xff], ["", "Num6", "", "Num5", "Num0", ""]),
}
KEY_SITES = {"bindings": 0x40f7d0, "replace": 0x42d5a0, "font": 0x4375e0}


def keyboard_config():
    """Encode the normal LoadConfigFromRegistry stream for three local players."""
    import struct
    import gzip_stream

    data = bytearray([0xb4, len(KEY_PROFILES)])
    for codes, _ in KEY_PROFILES.values():
        data.extend(codes)
    # One-, two- and three-player presets. Each entry is color, profile, name.
    for profile in (0, 0, 1, 0, 1, 2):
        name = list(KEY_PROFILES)[profile].encode("ascii")
        data.extend(struct.pack("<BBI", 2 * profile, profile, len(name)) + name)
    data.extend(bytes([0, 2, 2, 0]))  # Host three players, all local.
    data.extend(struct.pack("<BBiii", 1, 1, 30, 180, 30))
    data.extend(struct.pack("<iiiII", 0, 0, 0, 0, 0))  # Audio, history, level, empty score chain.
    return gzip_stream.encode(data)


AGENT = """
const at = key => Process.mainModule.base.add(sites[key] - 0x400000);
// Only change the time observed at the engine's own Win32 clock call sites.
// The menu seeds rand() before initializing the elapsed time clock.
let tick = 0, target = 0, waiting = false, initialized = false, dates = 0;
Interceptor.attach(at("dateApi").readPointer(), {
    onEnter(args) {
        if (this.returnAddress.equals(at("date").add(15))) this.time = args[0];
    },
    onLeave() {
        if (!this.time) return;
        dates++;
        const time = [2026, 1, 4, 15, 12, Math.floor(tick / 60000),
                      Math.floor(tick / 1000) % 60, tick % 1000];
        time.forEach((value, i) => this.time.add(2 * i).writeU16(value));
    }
});
Interceptor.attach(at("clockApi").readPointer(), {
    onEnter() {
        this.init = this.returnAddress.equals(at("init").add(6));
        this.update = this.returnAddress.equals(at("update").add(6));
    },
    onLeave(result) {
        if (this.init) {
            if (initialized || !dates) throw Error("unexpected clock initialization");
            initialized = true;
        }
        if (this.update) {
            if (!initialized || at("time").readU32() !== tick) throw Error("clock diverged");
            // Sample the gun cursor at its 10 ms cadence. Acknowledge only
            // after the game has rendered the last tick of this interval.
            if (tick < target) tick = Math.min(tick + 10, target);
            else if (waiting) {
                waiting = false;
                send({tick});
            }
        }
        if (this.init || this.update) result.replace(10000 + tick);
    }
});
rpc.exports.advance = function (ms) {
    if (waiting || ms <= tick) throw Error("invalid clock step");
    target = ms;
    waiting = true;
};
if (sites.bindings) {
    let dialog = null, constructing = false, number = 0;
    Interceptor.attach(at("bindings"), {
        onEnter(args) {
            constructing = true;
            dialog = {stage: "bindings" + (++number), empty: 0,
                      codes: Array.from(new Uint8Array(args[0].readByteArray(6)))};
        },
        onLeave() { constructing = false; }
    });
    Interceptor.attach(at("replace"), {
        onEnter(args) {
            if (!constructing || args[3].toInt32() !== 0) return;
            // 40f8f2 loads the pointer used by Replace at 40f8ff. Distinct
            // globals can point to the same pooled literal and render alike.
            const load = this.returnAddress.sub(0x12);
            if (load.readU8() !== 0xa1 || !load.add(1).readPointer().equals(at("emptyList")))
                throw Error("keyboard fallback does not use CListBox::emptyText");
            if (args[2].isNull() || !args[2].equals(at("emptyList").readPointer()) ||
                    args[2].readU16() !== 0) throw Error("missing empty binding string");
            dialog.empty++;
        }
    });
    Interceptor.attach(at("font"), {
        onEnter(args) {
            // Count the key column drawn onto the surface, excluding measurement.
            if (!dialog || args[2].isNull() || args[1].readS32() !== 510 ||
                    args[1].add(4).readS32() !== 236) return;
            dialog.text = args[0].readUtf16String();
            send(dialog);
            dialog = null;
        }
    });
}
const seen = new Set();
for (const stage of stages) {
    Interceptor.attach(at("stage_" + stage), {
        onEnter(args) {
            if (stage === 'keyboard') {
                if (!seen.has('balance')) return;
                const category = args[0].toUInt32() & 65535;
                const key = args[1].toUInt32() & 255;
                if (category === 1 && [17, 13, 27].includes(key))
                    send({stage, key});
                return;
            }
            if (seen.has(stage)) return;
            seen.add(stage);
            if (stage === 'splash')
                send({stage, image:args[0].toUInt32(), duration:args[1].toUInt32()});
            else send({stage});
        }
    });
}
Interceptor.attach(Process.getModuleByName('user32.dll').getExportByName('MessageBoxW'), {
    onEnter(args) { send({error:args[1].readUtf16String()}); }
});
Interceptor.flush();
"""

# These boxes check specific changes across stages of a single run.
TABS = (25, 27, 205, 255)
# The setup button keeps focus after the dialog closes. Compare it separately.
OPTIONS = (245, 186, 370, 350)
# Each selection must also change the indicated part of the previous screen.
# Check the local player limit, network choices and host-only count controls.
PLAYER_STEPS = [
    ("two", [(288, 214)], (280, 330, 16, 30)),
    # Re-enable the third row before moving focus to the local player count.
    # A disabled row can leave the shared radio icon dim in the original game.
    ("four", [(288, 247)], (258, 380, 155, 100)),
    ("one_local", [(288, 316)], (280, 308, 16, 32)),
    ("join", [(288, 130)], (258, 160, 185, 101)),
    ("three", [(288, 112), (288, 231), (288, 349)], (258, 160, 185, 101)),
]


def captures(mode):
    if mode == "bindings":
        return ["splash", "menu", "lobby", *KEY_PROFILES, "closed"]
    steps = [stage for stage, _, _ in PLAYER_STEPS] if mode == "multiplayer" else []
    return ["splash", "menu", *steps, "lobby", "setup", "preview", "ctrl_enter_input",
            "ctrl_enter", "cancel", "reopened", "selected", "opposite", "confirmed",
            "saved", "closed"]


def observe():
    import frida
    import winreg

    work = Path.cwd()
    if not (work.parent / "private-prefix").is_file():
        raise RuntimeError("Run via the isolated Wine launcher")
    with winreg.CreateKeyEx(winreg.HKEY_LOCAL_MACHINE, r"Software\SleepTeam\Bulanci", 0,
                            winreg.KEY_WRITE | winreg.KEY_WOW64_32KEY) as key:
        winreg.SetValueEx(key, "Windowed", 0, winreg.REG_DWORD, 1)
        if (work / "Config").is_file():
            winreg.SetValueEx(key, "Config", 0, winreg.REG_BINARY, (work / "Config").read_bytes())
        else:
            try:
                winreg.DeleteValue(key, "Config")
            except FileNotFoundError:
                pass

    # CBulanci::ReleaseObject removes *.tmp in GetTempPathW().
    temp = work / "temp"
    temp.mkdir()
    os.environ.update(TEMP=str(temp), TMP=str(temp))
    path = ctypes.create_unicode_buffer(2048)
    ctypes.windll.kernel32.GetTempPathW(len(path), path)
    if Path(path.value) != temp:
        raise RuntimeError("Unexpected temporary directory " + path.value)

    def receive(message, _):
        event = message.get("payload", {"error": str(message)})
        if "tick" in event:
            (work / f"at-{event['tick']}").touch()
            return
        print(json.dumps(event), flush=True)
        (work / event.get("stage", "failed")).touch()

    pid = frida.spawn([str(work / "bulanci.exe")], cwd=str(work), env=dict(os.environ))
    try:
        session = frida.attach(pid)
        script = session.create_script("const sites = " + Path("offsets.json").read_text() + ";\n"
                                       + "const stages = " + json.dumps(list(STAGES)) + ";\n" + AGENT)
        script.on("message", receive)
        script.load()
        frida.resume(pid)
        deadline = time.monotonic() + 150
        while time.monotonic() < deadline and not Path("done").exists():
            if session.is_detached:
                raise RuntimeError("Game exited before the replay finished")
            for step in work.glob("advance-*"):
                step.unlink()
                script.exports_sync.advance(int(step.name.split("-")[1]))
            time.sleep(0.03)
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def crop(frame, box):
    x, y, width, height = box
    return b"".join(frame[i:i + 3 * width] for i in
                    range(3 * (800 * y + x), 3 * (800 * (y + height) + x), 2400))


def compare_frame(name, reference, actual):
    if len(reference) != 800 * 600 * 3 or len(actual) != len(reference):
        raise AssertionError(f"{name} incomplete 800x600 RGB capture")
    if actual != reference:
        first = next(i for i, (a, b) in enumerate(zip(reference, actual)) if a != b)
        y, x = divmod(first // 3, 800)
        changed = sum(reference[i:i+3] != actual[i:i+3] for i in range(0, len(reference), 3))
        raise AssertionError(f"{name} first changed pixel at ({x}, {y}), {changed} differed")


def check_binding_rows(frames):
    # The key column starts at dialog origin (355, 215) plus (155, 21).
    # The 13-pixel font and three pixels of spacing keep blank rows in place.
    for before, after in [("localized", "named"), ("named", "unassigned")]:
        for i, (a, b) in enumerate(zip(KEY_PROFILES[before][1], KEY_PROFILES[after][1])):
            box = (510, 236 + 16 * i, 125, 16)
            if (crop(frames[before], box) == crop(frames[after], box)) != (a == b):
                raise AssertionError(f"{before} to {after} did not render row {i + 1} correctly")
    # Focus stays on the last player's button above the body of the dialog.
    body = (355, 245, 280, 150)
    if crop(frames["lobby"], body) != crop(frames["closed"], body):
        raise AssertionError("Closing the bindings did not restore the lobby")


def drive(work, runtime, mode):
    tick = 0

    def wait(stage, timeout=20):
        deadline = time.monotonic() + timeout
        while not (work / stage).exists():
            if child.poll() is not None or (work / "failed").exists() or time.monotonic() > deadline:
                raise RuntimeError(f"{work.name} did not reach {stage}\n{trace.read_text()}")
            time.sleep(0.05)

    def mouse(*args):
        subprocess.run(["xdotool", *map(str, args)], check=True)

    def advance(ms):
        nonlocal tick
        tick += ms
        (work / f"advance-{tick}").touch()
        wait(f"at-{tick}")

    def frame_rgb():
        frame = subprocess.check_output(
            ["import", "-window", window, "-depth", "8", "rgb:-"], timeout=5)
        if len(frame) != 800 * 600 * 3:
            raise ValueError(f"{work.name} expected 800x600, got {len(frame)} RGB bytes")
        return frame

    def aim(x, y):
        # Wait for the game to draw both red crosshair axes before clicking.
        deadline = time.monotonic() + 8
        mouse("mousemove", "--window", window, x, y)
        while time.monotonic() < deadline:
            time.sleep(0.2)
            frame = frame_rgb()
            row = frame[2400 * y:2400 * (y + 1)]
            column = memoryview(frame)[3 * x:]
            if (sum(r > g + 40 for r, g in zip(row[::3], row[1::3])) > 720 and
                    sum(r > g + 40 for r, g in zip(column[::2400], column[1::2400])) > 540):
                return
            mouse("mousemove", "--window", window, x - 3, y + 3,
                  "sleep", 0.15, "mousemove", "--window", window, x, y)
        raise AssertionError(f"{work.name} crosshair did not reach ({x}, {y})")

    def click(x, y, after_input=None, *, hold=False):
        aim(x, y)
        mouse("mousedown", 1, "sleep", 0.16, "mouseup", 1)
        time.sleep(0.36)
        if after_input:
            aim(750, 540)
            record(after_input)
        if not hold:
            advance(500)

    def record(name):
        previous = None
        for _ in range(16):
            frame = frame_rgb()
            if name == "splash" and (work / "menu").exists():
                raise AssertionError(f"{work.name} missed splash before menu")
            if frame == previous and max(frame) > 50:
                print(f"{work.name} captured {name} at {tick} ms", flush=True)
                (work / (name + ".rgb")).write_bytes(frame)
                return
            previous = frame
            time.sleep(0.25)
        raise AssertionError(f"{work.name} {name} remained blank or unstable")

    def capture(name):
        aim(750, 540)
        advance(2800)
        record(name)

    trace = work / "events.jsonl"
    with trace.open("wb") as stream, subprocess.Popen(
            ["wine", runtime / "python.exe", Path(__file__).resolve()],
            cwd=work, stdout=stream) as child:
        try:
            wait("WinMain", 100)
            wait("splash")
            window = subprocess.check_output(
                ["xdotool", "search", "--onlyvisible", "--name", "^Bulanci$"],
                text=True, timeout=5).splitlines()[0]
            record("splash")
            advance(4000)
            wait("start")
            capture("menu")
            click(286, 112)
            if mode == "multiplayer":
                for stage, points, _ in PLAYER_STEPS:
                    for point in points:
                        click(*point)
                    capture(stage)
            elif mode == "bindings":
                click(288, 231)
                click(288, 349)
            else:
                click(288, 196)
                click(288, 316)
            click(308, 528)
            wait("lobby")
            capture("lobby")
            if mode == "bindings":
                # Keep the animated lobby at one tick across all three dialogs.
                for i, name in enumerate(KEY_PROFILES):
                    click(300 + 130 * i, 232, hold=True)
                    wait(f"bindings{i + 1}")
                    aim(750, 540)
                    record(name)
                    click(495, 366, hold=True)
                aim(750, 540)
                record("closed")
            else:
                click(674, 272)
                wait("balance")
                capture("setup")
                click(556, 284)
                capture("preview")
                mouse("keydown", "Control_L", "sleep", 0.15, "keydown", "Return",
                      "sleep", 0.12, "keyup", "Return", "sleep", 0.12, "keyup", "Control_L")
                # Compare input effects at the same tick, before a moving film
                # scratch can cross the controls. Also capture the later animation.
                record("ctrl_enter_input")
                capture("ctrl_enter")
                mouse("key", "Escape")
                capture("cancel")
                click(670, 272)
                capture("reopened")
                click(432, 284, after_input="selected")
                capture("opposite")
                click(446, 338)
                capture("confirmed")
                click(670, 272)
                capture("saved")
                click(546, 338)  # Cancel by mouse after checking keyboard cancellation.
                capture("closed")
        finally:
            (work / "done").touch()
        if child.wait(timeout=20) or list(work.glob("*.txt")):
            raise RuntimeError(f"{work.name} reported a startup error\n{trace.read_text()}")


def run(name, exe, offsets, runtime, mode):
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        work = root / name
        work.mkdir()
        shutil.copyfile(exe, work / "bulanci.exe")
        (work / "offsets.json").write_text(json.dumps(offsets))
        if mode == "bindings":
            (work / "Config").write_bytes(keyboard_config())
        subprocess.run(["cp", "-a", "--reflink=auto", runtime / "wine", root / "wine"], check=True)
        (root / "private-prefix").touch()
        env = dict(os.environ, WINEPREFIX=str(root / "wine"), WINEDEBUG="-all",
                   LIBGL_ALWAYS_SOFTWARE="1")
        try:
            subprocess.run(["xvfb-run", "-a", "-s", "-screen 0 1280x1024x16 -nocursor",
                            sys.executable, __file__, str(work), str(runtime), mode], check=True, env=env)
        finally:
            subprocess.run(["wineserver", "-k"], env=env, timeout=10)
            subprocess.run(["wineserver", "-w"], env=env, timeout=15)
        events = [json.loads(line) for line in (work / "events.jsonl").read_text().splitlines()]
        keys = [event["key"] for event in events if event.get("stage") == "keyboard"]
        if keys != ([] if mode == "bindings" else [17, 13, 27]):
            raise AssertionError(f"{name} unexpected key sequence {keys}")
        events = [event for event in events if event.get("stage") != "keyboard"]
        expected = [{"stage": stage} for stage in STAGES if stage != "keyboard"]
        expected[list(STAGES).index("splash")].update(image=0x1013A, duration=4000)
        if mode == "bindings":
            expected = expected[:list(STAGES).index("lobby") + 1]
            for i, (codes, labels) in enumerate(KEY_PROFILES.values(), 1):
                expected.append(dict(stage=f"bindings{i}", codes=codes,
                                     text="\n".join(labels), empty=labels.count("")))
        if events != expected:
            raise AssertionError(f"{name} unexpected startup trace {events}")
        return {key: (work / (key + ".rgb")).read_bytes() for key in captures(mode)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build-dir", type=Path, default=ROOT / "build/native")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--multiplayer", dest="mode", action="store_const", const="multiplayer")
    modes.add_argument("--bindings", dest="mode", action="store_const", const="bindings")
    parser.set_defaults(mode="training")
    args = parser.parse_args()
    build = args.build_dir
    runtime = Path(os.getenv("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida")).resolve()
    sys.path.insert(0, str(ROOT / "scripts"))
    from display_loop import addresses
    sites = {"stage_" + k: v for k, v in STAGES.items()}
    data = {}
    if args.mode == "bindings":
        sites.update(KEY_SITES)
        data["emptyList"] = (0x4ae7a8, "?emptyText@CListBox@@2PB_WB")
    original, linked = addresses((build / "bulanci.exe").read_bytes(), build / "bulanci.map",
                                  extra_sites=sites, named_sites=data)
    reference = run("reference", ROOT / "orig/bulanci.exe", original, runtime, args.mode)
    actual = run("native", build / "bulanci.exe", linked, runtime, args.mode)
    for name in captures(args.mode):
        compare_frame(name, reference[name], actual[name])
        print(f"{name} matched all 480,000 pixels")
    if args.mode == "bindings":
        check_binding_rows(reference)
        print("Three keyboard dialogs matched, including three shared empty-string fallbacks")
        return
    changes = [
        ("reopened", "selected", (370, 248, 255, 28)),
        ("reopened", "selected", (375, 276, 245, 18)),
    ]
    if args.mode == "multiplayer":
        before = "menu"
        for after, _, box in PLAYER_STEPS:
            changes.append((before, after, box))
            before = after
    for before, after, box in changes:
        if crop(reference[before], box) == crop(reference[after], box):
            raise AssertionError(f"{before} to {after} did not change {box}")
    if reference["preview"] != reference["ctrl_enter_input"]:
        raise AssertionError("Ctrl+Enter changed the preview")
    for before, after, box in [
        ("setup", "reopened", (370, 248, 255, 28)),
        ("selected", "saved", (370, 248, 255, 28)),
        ("lobby", "confirmed", OPTIONS),
        ("lobby", "closed", OPTIONS),
    ]:
        if crop(reference[before], box) != crop(reference[after], box):
            raise AssertionError(f"{before} to {after} did not restore {box}")
    for label, box in [("balance text", (370, 248, 255, 28)), ("slider", (375, 276, 245, 18))]:
        if crop(reference["setup"], box) == crop(reference["preview"], box):
            raise AssertionError(f"Unchanged {label} during preview")
    if crop(reference["lobby"], OPTIONS) != crop(reference["cancel"], OPTIONS):
        raise AssertionError("Cancel did not restore the lobby")
    if sum(crop(reference["menu"], TABS)) <= sum(crop(reference["lobby"], TABS)):
        raise AssertionError("Menu tabs did not dim")


if __name__ == "__main__":
    if os.name == "nt":
        observe()
    elif len(sys.argv) == 4 and not sys.argv[1].startswith("-"):
        drive(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3])
    else:
        main()
