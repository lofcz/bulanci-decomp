"""Check Ctrl+Enter leaves the preview open, Escape cancels, and OK persists.

Run python scripts/frida/menu_startup.py [--build-dir DIR] after build_game.py.
Add --multiplayer to check player limits and join mode before opening a
three-player local lobby.
Requires the trace_leaf.sh runtime, Xvfb, xdotool and ImageMagick. No external
level packs are loaded. The game runs unmodified with default settings.
"""

import argparse
import ctypes
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time


ROOT = Path(__file__).resolve().parents[2]
STAGES = {
    "WinMain": (0x402680, "_WinMain@16"),
    "AppMain": (0x42AA60, "?AppMain@CDSApp@@SAHPAXPB_WPAUClassRegEntry@@@Z"),
    "factory": (0x402A90, "?CreateObject@CBulanci@@SAPAXXZ"),
    "constructor": (0x4026F0, "??0CBulanci@@QAE@XZ"),
    "config": (0x40A440, "?LoadConfigFromRegistry@CBulanciConfigStore@@QAEXXZ"),
    "create": (0x402B20, "?OnCreate@CBulanci@@UAEXXZ"),
    "preload": (0x402180, "?CDSApp_PreCreateHook@CBulanci@@UAEXXZ"),
    "pack": (0x401D80, "?OpenPackStream@CBulanci@@QAEPAVIDSStorage@@VCDsString@@HH@Z"),
    "run": (0x429D60, "?Run@CDSApp@@UAEGXZ"),
    "splash": (0x40FE30, "?LoadSplashImage@CAdvertising@@QAEXII@Z"),
    "menu": (0x4265E0, "??0CMenu@@QAE@I_N0@Z"),
    "start": (0x40C650, "?CStartGame1_BuildUi@CStartGame1@@QAEX_N@Z"),
    "lobby": (0x4104F0, "??0CStartGame2@@QAE@PAVCGame@@@Z"),
    "setup": (0x40E290, "??0CSetupDlg@@QAE@XZ"),
    "keyboard": (0x429CC0, "?QueueKeyEvent@CDSApp@@QAEXGE_N@Z"),
    "balance": (0x40E590, "?SetVolumeBinding@CSetupDlg@@QAEXH@Z"),
}
AGENT = """
const seen = new Set();
for (const [stage, rva] of Object.entries(OFFSETS)) {
    Interceptor.attach(Process.mainModule.base.add(rva), {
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

# Compare the whole splash. Later screens have a moving crosshair, portrait
# and scrolling poem. Check the static controls, including the dimmed tabs.
TABS = (25, 27, 205, 255)
# The setup button keeps focus after the dialog closes. Compare it separately.
OPTIONS = (245, 186, 370, 350)
LOBBY = [TABS, OPTIONS, (253, 53, 360, 60), (629, 259, 84, 28)]
DIALOG = [(350, 235, 290, 140)]
REGIONS = {
    "splash": [(0, 0, 800, 600)],
    "menu": [TABS, (248, 60, 258, 478)],
    "lobby": LOBBY,
    "setup": DIALOG,
    "preview": DIALOG,
    "ctrl_enter": DIALOG,
    "cancel": LOBBY,
    "reopened": DIALOG,
    "opposite": DIALOG,
    "confirmed": LOBBY,
    "saved": DIALOG,
    "closed": LOBBY,
}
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


def regions(multiplayer):
    if not multiplayer:
        return REGIONS
    return REGIONS | {stage: [(246, 78, 290, 463)] for stage, _, _ in PLAYER_STEPS}


def observe():
    import frida
    import winreg

    work = Path.cwd()
    if not (work.parent / "private-prefix").is_file():
        raise RuntimeError("Run via the isolated Wine launcher")
    with winreg.CreateKeyEx(winreg.HKEY_LOCAL_MACHINE, r"Software\SleepTeam\Bulanci", 0,
                            winreg.KEY_WRITE | winreg.KEY_WOW64_32KEY) as key:
        winreg.SetValueEx(key, "Windowed", 0, winreg.REG_DWORD, 1)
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
        print(json.dumps(event), flush=True)
        (work / event.get("stage", "failed")).touch()

    pid = frida.spawn([str(work / "bulanci.exe")], cwd=str(work), env=dict(os.environ))
    try:
        session = frida.attach(pid)
        script = session.create_script(AGENT.replace("OFFSETS", Path("offsets.json").read_text()))
        script.on("message", receive)
        script.load()
        frida.resume(pid)
        deadline = time.monotonic() + 150
        while time.monotonic() < deadline and not Path("done").exists():
            if session.is_detached:
                raise RuntimeError("Game exited before the replay finished")
            time.sleep(0.1)
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def crop(frame, box):
    x, y, width, height = box
    return b"".join(frame[i:i + 3 * width] for i in
                    range(3 * (800 * y + x), 3 * (800 * (y + height) + x), 2400))


def drive(work, runtime, multiplayer):
    boxes = regions(multiplayer)

    def wait(stage, timeout=20):
        deadline = time.monotonic() + timeout
        while not (work / stage).exists():
            if child.poll() is not None or (work / "failed").exists() or time.monotonic() > deadline:
                raise RuntimeError(f"{work.name} did not reach {stage}\n{trace.read_text()}")
            time.sleep(0.05)

    def mouse(*args):
        subprocess.run(["xdotool", *map(str, args)], check=True)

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

    def click(x, y):
        aim(x, y)
        mouse("mousedown", 1, "sleep", 0.16, "mouseup", 1)
        time.sleep(0.36)

    def capture(name):
        if name != "splash":
            aim(750, 540)
            time.sleep(2.4)
        previous = None
        for _ in range(16):
            frame = frame_rgb()
            if name == "splash" and (work / "menu").exists():
                raise AssertionError(f"{work.name} missed splash before menu")
            current = [crop(frame, box) for box in boxes[name]]
            if current == previous and all(max(region) > 50 for region in current):
                print(f"{work.name} captured {name}", flush=True)
                (work / (name + ".rgb")).write_bytes(frame)
                return
            previous = current
            time.sleep(0.25)
        raise AssertionError(f"{work.name} {name} remained blank or unstable")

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
            capture("splash")
            wait("start")
            capture("menu")
            click(286, 112)
            if multiplayer:
                for stage, points, _ in PLAYER_STEPS:
                    for point in points:
                        click(*point)
                    capture(stage)
            else:
                click(288, 196)
                click(288, 316)
            click(308, 528)
            wait("lobby")
            capture("lobby")
            click(674, 272)
            wait("balance")
            capture("setup")
            click(556, 284)
            capture("preview")
            mouse("keydown", "Control_L", "sleep", 0.15, "keydown", "Return",
                  "sleep", 0.12, "keyup", "Return", "sleep", 0.12, "keyup", "Control_L")
            capture("ctrl_enter")
            mouse("key", "Escape")
            capture("cancel")
            click(670, 272)
            capture("reopened")
            click(432, 284)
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


def linked_offsets(path):
    text = path.read_text(errors="replace")
    base = int(re.search(r"Preferred load address is ([\da-fA-F]+)", text)[1], 16)
    symbols = {}
    for line in text.splitlines():
        fields = line.split()
        if len(fields) >= 5 and fields[3] == "f":
            symbols[fields[1]] = int(fields[2], 16) - base
    return {key: symbols[symbol] for key, (_, symbol) in STAGES.items()}


def run(name, exe, offsets, runtime, multiplayer=False):
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        work = root / name
        work.mkdir()
        shutil.copyfile(exe, work / "bulanci.exe")
        (work / "offsets.json").write_text(json.dumps(offsets))
        subprocess.run(["cp", "-a", "--reflink=auto", runtime / "wine", root / "wine"], check=True)
        (root / "private-prefix").touch()
        env = dict(os.environ, WINEPREFIX=str(root / "wine"), WINEDEBUG="-all",
                   LIBGL_ALWAYS_SOFTWARE="1")
        try:
            subprocess.run(["xvfb-run", "-a", "-s", "-screen 0 1280x1024x16 -nocursor",
                            sys.executable, __file__, str(work), str(runtime),
                            "multiplayer" if multiplayer else "training"], check=True, env=env)
        finally:
            subprocess.run(["wineserver", "-k"], env=env, timeout=10)
            subprocess.run(["wineserver", "-w"], env=env, timeout=15)
        events = [json.loads(line) for line in (work / "events.jsonl").read_text().splitlines()]
        keys = [event["key"] for event in events if event.get("stage") == "keyboard"]
        if keys != [17, 13, 27]:
            raise AssertionError(f"{name} unexpected key sequence {keys}")
        events = [event for event in events if event.get("stage") != "keyboard"]
        expected = [{"stage": stage} for stage in STAGES if stage != "keyboard"]
        expected[list(STAGES).index("splash")].update(image=0x1013A, duration=4000)
        if events != expected:
            raise AssertionError(f"{name} unexpected startup trace {events}")
        return {key: (work / (key + ".rgb")).read_bytes() for key in regions(multiplayer)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build-dir", type=Path, default=ROOT / "build/native")
    parser.add_argument("--multiplayer", action="store_true")
    args = parser.parse_args()
    build = args.build_dir
    runtime = Path(os.getenv("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida")).resolve()
    linked = linked_offsets(build / "bulanci.map")
    original = {key: va - 0x400000 for key, (va, _) in STAGES.items()}
    reference = run("reference", ROOT / "orig/bulanci.exe", original, runtime, args.multiplayer)
    actual = run("native", build / "bulanci.exe", linked, runtime, args.multiplayer)
    changes = [
        ("reopened", "opposite", (370, 248, 255, 28)),
        ("reopened", "opposite", (375, 276, 245, 18)),
    ]
    if args.multiplayer:
        before = "menu"
        for after, _, box in PLAYER_STEPS:
            changes.append((before, after, box))
            before = after
    for before, after, box in changes:
        if crop(reference[before], box) == crop(reference[after], box):
            raise AssertionError(f"{before} to {after} did not change {box}")
    for before, after, box in [
        ("preview", "ctrl_enter", DIALOG[0]),
        ("setup", "reopened", (370, 248, 255, 28)),
        ("opposite", "saved", (370, 248, 255, 28)),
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
    for name, boxes in regions(args.multiplayer).items():
        a, b = reference[name], actual[name]
        for box in boxes:
            ref, got = crop(a, box), crop(b, box)
            if ref != got:
                first = next(i for i, pair in enumerate(zip(ref, got)) if pair[0] != pair[1])
                y, x = divmod(first // 3, box[2])
                raise AssertionError(f"{name} first changed pixel at ({box[0] + x}, {box[1] + y})")
        changed = sum(a[i:i+3] != b[i:i+3] for i in range(0, len(a), 3))
        print(f"{name} matched in all checked areas, {changed} other pixels differed")


if __name__ == "__main__":
    if os.name == "nt":
        observe()
    elif len(sys.argv) == 4 and not sys.argv[1].startswith("-"):
        drive(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3] == "multiplayer")
    else:
        main()
