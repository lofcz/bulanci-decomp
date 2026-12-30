"""Replay the training pause dialog on the selected release and the rebuilt routine.

Run python scripts/frida/pause_dialog.py on Linux with the Wine and Frida
runtime described in trace_leaf.sh, xdotool and ImageMagick. Use --native to
also check the linked game. Set BULANCI_RELEASE=1.82 for the newer release.
Disposable copies use the same level seed. Escape resumes the first pause
and the Continue button resumes the second.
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
SYMBOL = "?RunPauseDialog@CGaming@@QAEXXZ"
CURSOR_DRAW = "?Draw@CGunMouse@@UAEXXZ"
ARENA_CTOR = "??0CGaming@@QAE@PAVCGame@@@Z"
KEYBOARD_POLL = "?Poll@CDirectKeyb@@QAEXXZ"


AGENT = """
const at = rva => Process.mainModule.base.add(rva);
const first = at(ENTRY);
const end = first.add(SIZE);
let ready = false;
let trace = null;
let sounds = [];
let collected = null;
let pauses = 0;
function pauseTargets(list) {
    const data = list.readPointer();
    const size = list.add(8).readU32();
    if (size > list.add(4).readU32())
        throw Error("invalid pause list size");
    const targets = [];
    for (let i = size; i > 0; --i) {
        const entry = data.add(4 * (i - 1)).readPointer();
        const target = entry.add(4).readPointer();
        switch (entry.readU32()) {
        case 0:
            targets.push(["Clock", target.toString()]);
            break;
        case 1:
            targets.push(["Slot", target.add(16).readPointer().toString(), target.add(20).readU32()]);
            break;
        case 2:
            targets.push(["Playback", sounds.indexOf(target.toString())]);
            break;
        default:
            throw Error("unrecognized pause target");
        }
    }
    return targets;
}
Interceptor.attach(at(CURSOR_DRAW), {
    onEnter() {
        if (!ready) {
            ready = true;
            send("ready");
        }
    }
});
Interceptor.attach(at(ARENA_CTOR), {
    onEnter(args) { args[0].add(0xd4).writeU32(24591); }
});
let polls = 0;
Interceptor.attach(at(KEYBOARD_POLL), {
    onLeave() { if (++polls === 12) send("gameplay"); }
});
Interceptor.attach(first, {
    onEnter() {
        const players = at(ACTIVE_PLAYERS);
        const entries = players.readPointer();
        const count = players.add(8).readS32();
        sounds = [];
        for (let i = 0; i < count; ++i) {
            const player = entries.add(4 * i).readPointer();
            if (player.add(0x22).readU8())
                sounds.push(player.toString());
        }
        trace = [["active", sounds.length]];
    },
    onLeave() {
        send(trace);
        trace = null;
    }
});
for (const [name, rva] of Object.entries(HOOKS)) {
    Interceptor.attach(at(rva), {
        onEnter(args) {
            if (!trace || this.returnAddress.compare(first) < 0 ||
                    this.returnAddress.compare(end) >= 0)
                return;
            const call = [name];
            if (name === "CGaming.CollectPauseTimers")
                collected = args[0];
            if (collected && ["SuspendSlot", "SuspendClock", "Stop"].includes(name)) {
                trace.push(["targets", pauseTargets(collected)]);
                collected = null;
            }
            if (name === "SuspendSlot" || name === "ResumeSlot")
                call.push(this.context.ecx.toString(), args[0].toUInt32());
            else if (name === "SuspendClock" || name === "ResumeClock")
                call.push(this.context.ecx.toString());
            else if (name === "Append")
                call.push(args[1].toUInt32(), sounds.indexOf(args[2].toString()));
            else if (name === "SyncKeyLatchAfterModal")
                call.push(args[0].add(27).readU8());
            else if (name === "ResumePlayback")
                call.push(sounds.indexOf(this.context.ecx.toString()));
            else if (name === "Play" || name === "Stop") {
                call.push(args[0].toUInt32() & 255);
                if (name === "Stop" && call[1] === 0)
                    call.push(sounds.indexOf(this.context.ecx.toString()));
                else
                    call.push(this.context.ecx.toString());
            }
            else if (name === "DoModal") {
                send("paused" + ++pauses);
                this.dialog = this.context.ecx;
                for (let offset = 0x20; offset < 0x30; offset += 4)
                    call.push(this.dialog.add(offset).readS32());
            }
            trace.push(call);
        },
        onLeave(result) {
            if (this.dialog)
                trace.push(["result", result.toUInt32() & 0xffff]);
        }
    });
}
"""


def observe(work):
    import frida

    settings = json.loads((work / "offsets.json").read_text())
    offsets = settings["offsets"]
    hooks = {}
    for symbol in settings["calls"]:
        name, owner = symbol[1:].split("@")[:2]
        if name == "Free":  # High-volume allocator used by every subsystem.
            continue
        if name == "CollectPauseTimers":
            name = owner + "." + name
        hooks[name] = offsets[symbol]
    agent = AGENT.replace("ENTRY", str(offsets[SYMBOL])).replace("SIZE", str(settings["size"]))
    agent = agent.replace("CURSOR_DRAW", str(offsets[CURSOR_DRAW]))
    agent = agent.replace("ARENA_CTOR", str(offsets[ARENA_CTOR]))
    agent = agent.replace("KEYBOARD_POLL", str(offsets[KEYBOARD_POLL]))
    agent = agent.replace("ACTIVE_PLAYERS", str(offsets["?activePlayers@CDSAudioPlayer@@0VCDynPtrArray@@A"]))
    agent = agent.replace("HOOKS", json.dumps(hooks))
    traces, errors = [], []
    done = threading.Event()

    def receive(message, data):
        if message["type"] != "send":
            errors.append(message.get("stack", str(message)))
            done.set()
        elif message["payload"] in ("ready", "gameplay", "paused1", "paused2"):
            (work / message["payload"]).touch()
        else:
            traces.append(message["payload"])
            (work / ("resumed%d" % len(traces))).touch()

    pid = frida.spawn([str(work / "bulanci.exe")], cwd=str(work))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda *_: done.set())
        script = session.create_script(agent)
        script.on("message", receive)
        script.load()
        frida.resume(pid)
        for _ in range(1800):
            if (work / "done").exists() or done.wait(0.1):
                break
        if errors or len(traces) != 2 or not (work / "done").exists():
            raise RuntimeError(errors or "incomplete pause replay")
        (work / "trace.json").write_text(json.dumps(traces))
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def drive(work, runtime):
    import match_leaf as leaf

    def input_event(*args):
        subprocess.run(["xdotool", *map(str, args)], check=True)

    def click(x, y):
        input_event("mousemove", x, y)
        time.sleep(0.22)
        input_event("mousedown", 1)
        time.sleep(0.14)
        input_event("mouseup", 1)
        time.sleep(0.6)

    def escape():
        input_event("keydown", "Escape")
        time.sleep(0.22)
        input_event("keyup", "Escape")

    def capture(name):
        # The client is centered at (240, 212) in the private Xvfb screen.
        pixels = subprocess.check_output(["import", "-window", "root", "-crop",
                                          "306x90+487+467", "+repage", "-depth", "8", "rgb:-"])
        if len(pixels) != 306 * 90 * 3:
            raise RuntimeError("unexpected screen geometry")
        (work / name).write_bytes(pixels)

    command = ["wine", runtime / "python.exe", leaf.winpath(Path(__file__)),
               "--observe", leaf.winpath(work)]
    with subprocess.Popen(command) as child:
        def wait_for(event, timeout):
            deadline = time.monotonic() + timeout
            while not (work / event).exists():
                if child.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError(f"missing game event {event}")
                time.sleep(0.1)

        try:
            wait_for("ready", 65)
            time.sleep(0.8)
            click(527, 410)
            click(544, 741)
            click(544, 741)
            wait_for("gameplay", 60)
            capture("playing")
            for number in (1, 2):
                escape()
                wait_for(f"paused{number}", 10)
                time.sleep(2)
                capture(f"paused{number}")
                if number == 1:
                    escape()
                else:
                    click(542, 530)
                wait_for(f"resumed{number}", 10)
                time.sleep(2)
                capture(f"playing{number}")
        finally:
            (work / "done").touch()
        if child.wait(timeout=15):
            raise RuntimeError("Frida observer failed")


def check_pause(calls):
    count = calls[0][1]
    snapshots = [(i, row[1]) for i, row in enumerate(calls) if row[0] == "targets"]
    if len(snapshots) != 1:
        raise AssertionError("missing or repeated pause target list")
    index, targets = snapshots[0]
    if not {"Slot", "Clock"}.issubset({t[0] for t in targets}):
        raise AssertionError(("missing timers or video", targets))
    if [t[1] for t in targets if t[0] == "Playback"] != list(range(count)):
        raise AssertionError(("active player order", count, targets))
    collected = calls[1:index - count]
    appended = calls[index - count:index]
    if appended != [["Append", 2, i] for i in reversed(range(count))]:
        raise AssertionError(("audio collection", count, appended))
    if not collected or collected[0] != ["BeginMessageBuffering"]:
        raise AssertionError(("pause start", collected))

    suspend = [["Stop", 0, *args] if name == "Playback" else ["Suspend" + name, *args]
               for name, *args in targets]
    resume = [["Resume" + name, *args] for name, *args in targets]
    loops = [call[2] for call in calls if call[:2] == ["Play", 1]]
    if len(loops) != 1:
        raise AssertionError(("pause loop", loops))
    dialog = [["RefreshInputChainCursor"], ["Play", 1, loops[0]],
              ["DoModal", 247, 255, 553, 345], ["result", 0x80CA],
              ["Stop", 1, loops[0]], ["RefreshInputChainCursor"]]
    expected = suspend + dialog + resume + [
        ["SyncKeyLatchAfterModal", 1], ["EndMessageBuffering"], ["Resize"]]
    if calls[index + 1:] != expected:
        raise AssertionError(("pause target restoration", expected, calls[index + 1:]))
    return collected


def verify(ref, test):
    traces = json.loads((ref / "trace.json").read_text())
    actual = json.loads((test / "trace.json").read_text())
    if len(traces) != 2 or len(actual) != 2:
        raise AssertionError("expected Escape and Continue replays")
    for number, (original, rebuilt) in enumerate(zip(traces, actual), 1):
        if check_pause(original) != check_pause(rebuilt):
            raise AssertionError(f"pause {number} collection sequence changed")

        # The world can advance at different rates behind the translucent panel.
        # Compare its caption and all three controls in the actual game frame.
        for x, y, width, height in ((78, 15, 150, 20), (16, 50, 274, 24)):
            def crop(path):
                data = path.read_bytes()
                return b"".join(data[(j*306+x)*3:(j*306+x+width)*3] for j in range(y, y+height))

            expected = crop(ref / f"paused{number}")
            if crop(test / f"paused{number}") != expected:
                raise AssertionError(f"pause {number} differs at ({x}, {y})")
            for work in (ref, test):
                if expected in (crop(work / "playing"), crop(work / f"playing{number}")):
                    raise AssertionError("pause controls did not appear and clear")
        print(f"{test.name} pause {number} verified all targets and matched the rendered title and buttons")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", nargs="?", const=True, type=Path, help="also test the linked game")
    parser.add_argument("--observe", type=Path, help=argparse.SUPPRESS)
    parser.add_argument("--display", type=Path, help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.observe:
        observe(args.observe)
        return
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf

    runtime = Path(os.getenv("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida")).resolve()
    if args.display:
        drive(args.display, runtime)
        return
    import check_matches
    import release
    functions = check_matches.submissions()
    sites = {row["symbol"]: va for va, row in functions.items()
             if row["symbol"] in (SYMBOL, CURSOR_DRAW, ARENA_CTOR, KEYBOARD_POLL)}
    entry = sites[SYMBOL]
    routine = functions[entry]
    targets = routine["bindings"]
    calls = [name for name, va in targets.items() if va in functions and name.startswith("?")]
    reference = leaf.reference_image()
    original = leaf.original(entry, routine["size"])
    obj = leaf.compile_unit(ROOT / routine["source"])
    _, code = leaf.function(obj, entry, SYMBOL, targets)
    if len(code) != len(original) or reference.count(original) != 1:
        raise ValueError("unexpected pause routine extent")
    env = dict(os.environ, WINEPREFIX=str(runtime / "wine"), WINEDEBUG="-all",
               LIBGL_ALWAYS_SOFTWARE="1")
    with tempfile.TemporaryDirectory() as temp:
        ref = Path(temp) / "reference"
        addresses = targets | sites
        offsets = {name: va - 0x400000 for name, va in addresses.items()}
        cases = [(ref, reference, offsets),
                 (Path(temp) / "rebuilt", reference.replace(original, code, 1), offsets)]
        if args.native:
            from native_registration import symbols
            game = args.native
            if game is True:
                game = ROOT / ("build/native" + release.SUFFIX) / "bulanci.exe"
            image = game.read_bytes()
            linked = symbols(image, game.with_suffix(".map"))
            cases.append((Path(temp) / "native", image, {name: linked[name] for name in offsets}))
        for work, image, locations in cases:
            work.mkdir()
            (work / "bulanci.exe").write_bytes(image)
            settings = dict(offsets=locations, calls=calls, size=len(code))
            (work / "offsets.json").write_text(json.dumps(settings))
            subprocess.run(["flock", "-o", runtime / "trace.lock", "xvfb-run", "-a", "-s",
                            "-screen 0 1280x1024x16", sys.executable, __file__,
                            "--display", str(work)], check=True, env=env)
            if work != ref:
                verify(ref, work)


if __name__ == "__main__":
    main()
