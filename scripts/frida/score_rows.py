"""Compare retail score rows and pixels against the rebuilt VC8 constructor.

Set BULANCI_RELEASE to select 1.80 or 1.82. Pass --native [EXE] for a linked game.
Use --scenario all to include a single-point fixture and two local players.

Run python scripts/frida/score_rows.py with the pause_dialog.py Wine runtime,
Xvfb, xdotool and ImageMagick. Only disposable local game copies are used.
"""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import time

ROOT = Path(__file__).resolve().parents[2]
ENTRY = 0x411010
SITES = dict(menu=0x424610, lobby=0x414790, arena=0x41ff90, player=0x417640, pause=0x411df0,
             modal=0x42d1a0, flush=0x42bae0, row=0x409bc0, score=ENTRY, close=0x40e120,
             copyScore=0x412850, setDeaths=0x4128a0, rank=0x4126e0, poll=0x412160)


def build(row):
    import match_leaf as leaf

    obj = leaf.compile_unit(ROOT / row["source"])
    entry = int(row["va"], 0)
    _, code = leaf.function(obj, entry, row["symbol"], row["bindings"])
    image = leaf.reference_image()
    offset = image.index(leaf.original(entry, row["size"]))
    if not 0 < len(code) <= row["size"]:
        raise ValueError("score constructor does not fit its retail extent")
    return image, image[:offset] + code + image[offset + len(code):]


AGENT = """
const {sites, scenario} = OPTIONS;
const at = name => Process.mainModule.base.add(sites[name]);
let rendered = false, scoring = false;
let enteringLobby = false, pauseDialog, scoreboard, pendingFrame;
Interceptor.attach(at("lobby"), {onEnter() { enteringLobby = true; }});
Interceptor.attach(at("pause"), {onEnter() { pauseDialog = this.context.ecx; }});
// CGaming constructs a hidden pause dialog long before Escape. Wait for
// the corresponding modal loop and the first subsequent screen update.
Interceptor.attach(at("modal"), {onEnter() {
    const view = this.context.ecx;
    if (enteringLobby) {
        enteringLobby = false;
        pendingFrame = "lobby";
    } else if (pauseDialog && view.equals(pauseDialog)) pendingFrame = "paused";
    else if (scoreboard && view.equals(scoreboard)) pendingFrame = "score";
}});
Interceptor.attach(at("flush"), {onLeave() {
    if (pendingFrame) {
        send(pendingFrame);
        pendingFrame = null;
    }
}});
Interceptor.attach(at("player"), {onEnter() {
    if (!rendered) { rendered = true; send('rendered'); }
}});
let polls = 0;
Interceptor.attach(at("poll"), {
    onLeave() { if (++polls === 12) send("inputReady"); }
});
Interceptor.attach(at("rank"), {onEnter(args) {
    if (scoring) send({slot:args[0].toInt32() & 255});
}});
let ready = false;
Interceptor.attach(at("menu"), {onEnter() {
    if (!ready) { ready = true; send('ready'); }
}});
Interceptor.attach(at("arena"), {
    onEnter(args) { args[0].add(0xd4).writeU32(24591); },
    onLeave() { send('playing'); }
});
Interceptor.attach(at("row"), {onEnter(args) {
    const item = this.context.ecx;
    const score = item.add(0x14).readS32() - item.add(0x18).readS32();
    send([score, args[3].toInt32(), args[4].toInt32() & 255]);
}});
Interceptor.attach(at("score"), {
    onEnter(args) {
        scoreboard = this.context.ecx;
        const game = args[0], count = scenario === "duo" ? 2 : 1;
        if (game.add(0xd8).readU8() !== count || game.add(0x37).readU8() !== count)
            throw Error("unexpected total or local player count");
        // The player can die before Escape on a slow host. Supply the same
        // round totals through CGame before CScore ranks or highlights anyone.
        const copy = new NativeFunction(at("copyScore"), 'void',
            ['pointer', 'uint8', 'uint', 'pointer'], {abi:'thiscall'});
        const deaths = new NativeFunction(at("setDeaths"), 'void',
            ['pointer', 'uint8', 'int'], {abi:'thiscall'});
        const points = scenario === "single" ? 1 : 0;
        const totals = Memory.alloc(16);
        totals.writeByteArray(new Uint32Array([0, points, 0, 0]).buffer);
        for (let slot = 0; slot < count; ++slot) {
            copy(game, slot, points, totals);
            deaths(game, slot, 0);
        }
        scoring = true;
    },
    onLeave() { scoring = false; }
});
Interceptor.attach(at("close"), {onLeave() { send('closed'); }});
Interceptor.attach(Process.getModuleByName("user32.dll").getExportByName("MessageBoxW"), {
    onEnter(args) { send({error: args[1].readUtf16String()}); }
});
Interceptor.flush();
"""


def observe():
    import frida
    import winreg

    if not Path("../wine/drive_c/windows").samefile("C:/windows"):
        raise RuntimeError("Run via the isolated Wine launcher")
    work = Path.cwd()
    temp = work / "temp"
    temp.mkdir()
    os.environ.update(TEMP=str(temp), TMP=str(temp))
    # Each run must start with factory scores in the disposable registry.
    with winreg.CreateKeyEx(winreg.HKEY_LOCAL_MACHINE, r"Software\SleepTeam\Bulanci", 0,
                            winreg.KEY_WRITE | winreg.KEY_WOW64_32KEY) as key:
        winreg.SetValueEx(key, "Windowed", 0, winreg.REG_DWORD, 1)
        try:
            winreg.DeleteValue(key, "Config")
        except FileNotFoundError:
            pass

    rows, slots, errors = [], [], []
    done = threading.Event()

    def receive(message, _):
        if message["type"] != "send":
            errors.append(message.get("stack", str(message)))
            done.set()
        elif isinstance(message["payload"], dict) and "error" in message["payload"]:
            errors.append(message["payload"]["error"])
            done.set()
        elif isinstance(message["payload"], dict):
            slots.append(message["payload"]["slot"])
        elif isinstance(message["payload"], list):
            rows.append(message["payload"])
        elif message["payload"] == "closed":
            Path("closed").touch()
            done.set()
        else:
            Path(message["payload"]).touch()

    pid = frida.spawn([str(work / "bulanci.exe")], cwd=str(work), env=dict(os.environ))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda *_: done.set())
        script = session.create_script(AGENT.replace("OPTIONS", Path("options.json").read_text()))
        script.on("message", receive)
        script.load()
        frida.resume(pid)
        if not done.wait(240):
            raise TimeoutError("score dismissal")
        if errors or not Path("closed").exists():
            raise RuntimeError(errors or "game detached before score dismissal")
        print(json.dumps([rows, slots]))
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def replay(work, runtime, scenario, env, frames):
    import match_leaf as leaf

    command = ["wine", runtime / "python.exe", "-B", leaf.winpath(Path(__file__)), "--observe"]
    with subprocess.Popen(command, cwd=work, env=env, stdout=subprocess.PIPE) as child:
        def wait_for(event, timeout=55):
            deadline = time.monotonic() + timeout
            while not (work / event).exists():
                if child.poll() is not None or time.monotonic() > deadline:
                    child.terminate()
                    raise RuntimeError("missing " + event)
                time.sleep(0.1)

        def click(x, y):
            subprocess.run(["xdotool", "mousemove", str(x), str(y), "sleep", ".22",
                            "mousedown", "1", "sleep", ".14", "mouseup", "1", "sleep", ".6"], check=True)

        wait_for("ready", 180)
        time.sleep(0.8)
        if scenario == "duo":
            click(527, 428)
            click(527, 546)
        else:
            click(527, 410)
        click(544, 741)
        wait_for("lobby")
        click(544, 741)
        wait_for("playing")
        wait_for("rendered")
        wait_for("inputReady")
        subprocess.run(["xdotool", "keydown", "Escape", "sleep", ".55", "keyup", "Escape"], check=True)
        wait_for("paused")
        time.sleep(2)
        click(736, 528)
        wait_for("score")
        time.sleep(2)
        # Exclude the podium animation, which has its own wall-clock phase.
        regions = [(320, 30, 360, 415), (320, 110, 360, 610)]
        if scenario != "duo":
            regions.append((360, 200, 565, 395))
        pixels = []
        for width, height, x, y in regions:
            crop = f"{width}x{height}+{x}+{y}"
            data = subprocess.check_output(["import", "-window", "root", "-crop", crop,
                                            "+repage", "-depth", "8", "rgb:-"])
            if len(data) != width * height * 3 or len(set(data)) < 2:
                raise AssertionError("invalid score capture " + crop)
            if frames:
                frames.mkdir(parents=True, exist_ok=True)
                (frames / f"{work.name}-{crop}.ppm").write_bytes(f"P6\n{width} {height}\n255\n".encode() + data)
            pixels.append(data)
        subprocess.run(["xdotool", "keydown", "Return", "sleep", ".22", "keyup", "Return"], check=True)
        output, _ = child.communicate(timeout=40)
        if child.returncode:
            raise RuntimeError("score observer failed")
        return json.loads(output), pixels


def main():
    if "--observe" in sys.argv:
        return observe()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", nargs="?", type=Path, const=True)
    parser.add_argument("--scenario", choices=["tied", "single", "duo", "all"], default="tied")
    parser.add_argument("--frames", type=Path, help="save the compared score regions as PPM images")
    parser.add_argument("--display", action="store_true", help=argparse.SUPPRESS)
    args = parser.parse_args()
    if not args.display:
        subprocess.run(["xvfb-run", "-a", "-s", "-screen 0 1280x1024x16 -nocursor",
                        sys.executable, __file__, "--display", *sys.argv[1:]], check=True)
        return
    sys.path.insert(0, str(ROOT / "scripts"))
    import check_matches
    import match_leaf as leaf
    import release
    runtime = Path(os.getenv("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida")).resolve()
    entries = check_matches.submissions()
    sites = {key: release.address(va) for key, va in SITES.items()}
    reference = {key: va - 0x400000 for key, va in sites.items()}
    if args.native:
        import native_registration
        game = ROOT / ("build/native" + release.SUFFIX) / "bulanci.exe" if args.native is True else args.native
        original, candidate = leaf.reference_image(), game.read_bytes()
        symbols = native_registration.symbols(candidate, game.with_suffix(".map"))
        linked = {key: symbols[entries[va]["symbol"]] for key, va in sites.items()}
    else:
        original, candidate = build(entries[sites["score"]])
        linked = reference
    scenarios = ["tied", "single", "duo"] if args.scenario == "all" else [args.scenario]
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        env = dict(os.environ, WINEPREFIX=str(root / "wine"), WINEDEBUG="-all",
                   WINEDLLOVERRIDES="winemenubuilder.exe=d", LIBGL_ALWAYS_SOFTWARE="1",
                   WINE_D3D_CONFIG="csmt=0", LP_NUM_THREADS="2")
        try:
            for scenario in scenarios:
                results = []
                for name, image, sites in [("retail", original, reference), ("candidate", candidate, linked)]:
                    work = root / f"{scenario}-{name}"
                    work.mkdir()
                    (work / "bulanci.exe").write_bytes(image)
                    (work / "options.json").write_text(json.dumps(dict(sites=sites, scenario=scenario)))
                    results.append(replay(work, runtime, scenario, env, args.frames))
                compare(scenario, *results)
        finally:
            subprocess.run(["wineserver", "-k"], env=env, timeout=10)
            subprocess.run(["wineserver", "-w"], env=env, timeout=30)


def compare(scenario, retail, candidate):
    (rows, slots), pixels = retail
    if candidate[0] != retail[0]:
        raise AssertionError(("score rows or slots differ", retail[0], candidate[0]))
    if candidate[1] != pixels:
        raise AssertionError(f"{scenario} score rendering differs")
    if scenario == "duo":
        if rows or sorted(slots) != [0, 1]:
            raise AssertionError(("expected two local players", rows, slots))
    else:
        expected = [[20, 1, 0], [15, 2, 0], [10, 3, 0], [5, 4, 0]]
        expected += [[1, 5, 1], [0, 6, 0]] if scenario == "single" else [[0, 5, 1], [0, 5, 0]]
        if rows != expected or slots != [0]:
            raise AssertionError(("unexpected scoreboard", rows, slots))
    print(scenario, "matching rows, player slots and pixels", rows, slots, flush=True)


if __name__ == "__main__":
    main()
