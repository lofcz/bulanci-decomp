"""Replay the training pause dialog against 41C290 rebuilt from CGaming.cpp.

Run python scripts/frida/pause_dialog.py on Linux with the Wine and Frida
runtime described in trace_leaf.sh, xdotool and ImageMagick. Use --native to
also check the linked game in build/native. Disposable copies use the same
level seed. Escape resumes the first pause and the
Continue button resumes the second. This checks behavior separately from
the compiler byte-match ledger.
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
ENTRY = 0x41C290
SIZE = 0x295
SYMBOL = "?RunPreMatchModal@CGaming@@QAEXXZ"
CURSOR_DRAW = "?Draw@CGunMouse@@UAEXXZ"
ARENA_CTOR = "??0CGaming@@QAE@PAVCGame@@@Z"
TARGETS = {
    "__ehhandler$?RunPreMatchModal@CGaming@@QAEXXZ": 0x4773FB,
    "___security_cookie": 0x4B0E44,
    "?BeginMessageBuffering@CGame@@QAEXXZ": 0x412520,
    "_DAT_004b3b88": 0x4B3B88,
    "?CollectPauseTimers@CGaming@@QAEXPAVCDynPtrArray@@@Z": 0x41B620,
    "?GetFirst@CDSChain@@QAEPAVCDSChained@@XZ": 0x42F7C0,
    "?GetNext@CDSChain@@QAEPAVCDSChained@@PAV2@@Z": 0x42F920,
    "?CollectPauseTimers@CGame@@QAEXPAVCDynPtrArray@@@Z": 0x412FA0,
    "?QueueActiveTimers@CLevelScript@@QAEXPAVCDynPtrArray@@@Z": 0x41BAB0,
    "?activePlayers@@3VCDynPtrArray@@A": 0x4B020C,
    "?Append@PauseEntry@@SAXPAVCDynPtrArray@@W4Kind@1@PAX@Z": 0x41AD80,
    "?CDSAudioPlayer_Stop@CDSAudioPlayer@@QAEXE@Z": 0x43A4A0,
    "?Scheduler_SuspendSlot@IDSUpdated@@QAEXI@Z": 0x42F300,
    "?SuspendClock@CDSVideoPlayer@@QAEXXZ": 0x439880,
    "_DAT_004b3bd8": 0x4B3BD8,
    "?RefreshInputChainCursor@CDSView@@SAXXZ": 0x42C700,
    "?CDSAudioPlayer_Play@CDSAudioPlayer@@QAEXE@Z": 0x43A9D0,
    "?CDSView_DoModal@CDSView@@QAEGPAX@Z": 0x42D1A0,
    "?ResumePlayback@CDSAudioPlayer@@QAEXXZ": 0x43AA70,
    "?Scheduler_ResumeSlot@IDSUpdated@@QAEXIH@Z": 0x42F330,
    "?ResumeClock@CDSVideoPlayer@@QAEXXZ": 0x439970,
    "_DAT_004b7c94": 0x4B7C94,
    "?Free@CDSAllocator@@QAEXPAX@Z": 0x42F720,
    "?SyncKeyLatchAfterModal@CDSApp@@QAEXPBE@Z": 0x429F70,
    "?DrainRecordedNetMessages@CGame@@QAEXXZ": 0x415F80,
    "?CDSPtrSlotVec_Resize@CDSPtrSlotVec@@QAEXH@Z": 0x406340,
    "@__security_check_cookie@4": 0x447BD5,
}


AGENT = """
const at = rva => Process.mainModule.base.add(rva);
const first = at(ENTRY);
const end = first.add(SIZE);
let ready = false;
let trace = null;
let sounds = [];
let pauses = 0;
Interceptor.attach(at(CURSOR_DRAW), {
    onEnter() {
        if (!ready) {
            ready = true;
            send("ready");
        }
    }
});
Interceptor.attach(at(ARENA_CTOR), {
    // Set the same CGame::seed before level initialization.
    onEnter(args) { args[0].add(0xd4).writeU32(24591); },
    onLeave() { send("gameplay"); }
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
            if (name.startsWith("Scheduler_"))
                call.push(args[0].toUInt32());
            else if (name === "Append")
                call.push(args[1].toUInt32(), sounds.indexOf(args[2].toString()));
            else if (name === "SyncKeyLatchAfterModal")
                call.push(args[0].add(27).readU8());
            else if (name === "ResumePlayback")
                call.push(sounds.indexOf(this.context.ecx.toString()));
            else if (name.startsWith("CDSAudioPlayer_")) {
                call.push(args[0].toUInt32() & 255);
                if (name === "CDSAudioPlayer_Stop" && call[1] === 0)
                    call.push(sounds.indexOf(this.context.ecx.toString()));
            }
            else if (name === "CDSView_DoModal") {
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

    offsets = json.loads((work / "offsets.json").read_text())
    hooks = {}
    for symbol, address in TARGETS.items():
        if not symbol.startswith("?") or not 0x401000 <= address <= 0x447100:
            continue
        name, owner = symbol[1:].split("@")[:2]
        if name == "Free":  # High-volume allocator used by every subsystem.
            continue
        if name == "CollectPauseTimers":
            name = owner + "." + name
        hooks[name] = offsets[symbol]
    agent = AGENT.replace("ENTRY", str(offsets[SYMBOL])).replace("SIZE", str(SIZE))
    agent = agent.replace("CURSOR_DRAW", str(offsets[CURSOR_DRAW]))
    agent = agent.replace("ARENA_CTOR", str(offsets[ARENA_CTOR]))
    agent = agent.replace("ACTIVE_PLAYERS", str(offsets["?activePlayers@@3VCDynPtrArray@@A"]))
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
        for _ in range(900):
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
            wait_for("gameplay", 20)
            time.sleep(6)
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


def check_audio(calls):
    # A sample can finish between two wall-clock runs. Verify each player's
    # identity and order against the active list observed on that entry.
    count = calls[0][1]
    appended = [c[1:] for c in calls if c[0] == "Append"]
    stopped = [c[2] for c in calls if c[:2] == ["CDSAudioPlayer_Stop", 0]]
    resumed = [c[1] for c in calls if c[0] == "ResumePlayback"]
    if appended != [[2, i] for i in reversed(range(count))]:
        raise AssertionError(("audio collection", count, appended))
    if stopped != list(range(count)) or resumed != stopped:
        raise AssertionError(("audio restoration", count, stopped, resumed))
    return [c for c in calls[1:] if c[0] not in ("Append", "ResumePlayback")
            and c[:2] != ["CDSAudioPlayer_Stop", 0]]


def verify(ref, test):
    traces = json.loads((ref / "trace.json").read_text())
    actual = json.loads((test / "trace.json").read_text())
    if list(map(check_audio, traces)) != list(map(check_audio, actual)):
        raise AssertionError(f"pause call sequence changed\nreference {traces}\nrebuilt {actual}")
    for number, calls in enumerate(traces, 1):
        for stop, start in (("Scheduler_SuspendSlot", "Scheduler_ResumeSlot"),
                            ("SuspendClock", "ResumeClock")):
            before = [c[1:] for c in calls if c[0] == stop]
            after = [c[1:] for c in calls if c[0] == start]
            if not before or before != after:
                raise AssertionError((stop, before, after))
        for call in (["BeginMessageBuffering"], ["CDSView_DoModal", 247, 255, 553, 345],
                     ["result", 0x80CA], ["SyncKeyLatchAfterModal", 1], ["DrainRecordedNetMessages"]):
            if call not in calls:
                raise AssertionError(f"missing pause event {call}")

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
        print(f"{test.name} pause {number} matched {len(calls)} calls and the rendered title and buttons")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true", help="also test build/native/bulanci.exe")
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
    reference = leaf.reference_image()
    original = leaf.original(ENTRY, SIZE)
    obj = leaf.compile_unit(ROOT / "src/bulanci/CGaming.cpp")
    _, code = leaf.function(obj, ENTRY, SYMBOL, TARGETS)
    if len(code) != SIZE or reference.count(original) != 1:
        raise ValueError("unexpected pause routine extent")
    env = dict(os.environ, WINEPREFIX=str(runtime / "wine"), WINEDEBUG="-all",
               LIBGL_ALWAYS_SOFTWARE="1")
    with tempfile.TemporaryDirectory() as temp:
        ref = Path(temp) / "reference"
        addresses = {**TARGETS, SYMBOL: ENTRY, CURSOR_DRAW: 0x424610, ARENA_CTOR: 0x41FF90}
        offsets = {name: va - 0x400000 for name, va in addresses.items()}
        cases = [(ref, reference, offsets),
                 (Path(temp) / "rebuilt", reference.replace(original, code, 1), offsets)]
        if args.native:
            from native_registration import symbols
            game = ROOT / "build/native/bulanci.exe"
            image = game.read_bytes()
            linked = symbols(image, game.with_suffix(".map"))
            cases.append((Path(temp) / "native", image, {name: linked[name] for name in offsets}))
        for work, image, locations in cases:
            work.mkdir()
            (work / "bulanci.exe").write_bytes(image)
            (work / "offsets.json").write_text(json.dumps(locations))
            subprocess.run(["flock", "-o", runtime / "trace.lock", "xvfb-run", "-a", "-s",
                            "-screen 0 1280x1024x16", sys.executable, __file__,
                            "--display", str(work)], check=True, env=env)
            if work != ref:
                verify(ref, work)


if __name__ == "__main__":
    main()
