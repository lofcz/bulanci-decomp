"""Replay balance preview, cancellation and acceptance on disposable Wine copies.

Run python scripts/frida/setup_dialog.py with the runtime in trace_leaf.sh,
xdotool and ImageMagick. The windowed reference uses an 800 x 600 client.
This tests behavior separately from the byte match ledger.
"""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import time


ROOT = Path(__file__).resolve().parents[2]
ENTRY = 0x402290
SYMBOL = "?ShowSetupDialog@CBulanci@@QAEXPAVCDSView@@@Z"
TARGETS = {
    "__ehhandler$" + SYMBOL: 0x47428B,
    "___security_cookie": 0x4B0E44,
    "??0CSetupDlg@@QAE@XZ": 0x40E290,
    "?SetVolumeBinding@CSetupDlg@@QAEXH@Z": 0x40E590,
    "?SetPosition@CDSView@@QAEXHH@Z": 0x42CC80,
    "?OffsetRectAndAdapt@CDSView@@QAEXHH@Z": 0x42CC30,
    "?DoModal@CDSView@@QAEGPAV1@@Z": 0x42D1A0,
    "?PostEvent@IDSEventHandler@@QAE_NW4Category@CDSEventRecord@@GII@Z": 0x42F390,
    "?SetChannelBalance@CDSAudioPlayer@@SAXH@Z": 0x4223E0,
    "??1CWindow@@UAE@XZ": 0x401910,
}

AGENT = """
const base = Process.mainModule.base;
let count = 0;
Interceptor.attach(base.add(0x2290), {
    onEnter() {
        this.balance = this.context.ecx.add(0x2fe);
        send({entry: this.balance.readS32()});
    },
    onLeave() { send({saved: this.balance.readS32(), count: ++count}); }
});
Interceptor.attach(base.add(0x223e0), {
    onEnter(args) { send({preview: args[0].toInt32()}); }
});
Interceptor.attach(base.add(0x2d1a0), {
    onEnter() {
        this.setup = this.returnAddress.equals(base.add(0x2331));
    },
    onLeave(result) {
        if (this.setup) send({modal: result.toUInt32() & 65535});
    }
});
"""


def observe(agent=AGENT):
    import frida

    done = threading.Event()
    events = []

    def receive(message, data):
        if message["type"] != "send":
            print(message, file=sys.stderr)
            done.set()
            return
        event = message["payload"]
        events.append(event)
        if event.get("count") == 3:
            done.set()

    pid = frida.spawn([str(Path.cwd() / "bulanci.exe")], cwd=str(Path.cwd()))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda *args: done.set())
        script = session.create_script(agent)
        script.on("message", receive)
        script.load()
        frida.resume(pid)
        done.wait(80)
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass
    print(json.dumps(events))


def replay(work, runtime, observer=__file__, exercise=None):
    def mouse(*args):
        subprocess.run(["xdotool", *map(str, args)], check=True)

    def click(x, y):
        mouse("mousemove", "--window", window, x, y)
        time.sleep(0.21)
        mouse("mousedown", 1)
        time.sleep(0.16)
        mouse("mouseup", 1)
        time.sleep(0.36)

    def capture(name, park=True):
        # A captured drag can already have both crosshair axes outside the dialog.
        if park:
            mouse("mousemove", "--window", window, 164, 160)
        time.sleep(2.3)
        previous = None
        for _ in range(12):
            pixels = subprocess.check_output(
                ["import", "-window", window, "-crop", "290x140+350+235",
                 "+repage", "-depth", "8", "rgb:-"])
            if pixels == previous:
                (work / name).write_bytes(pixels)
                return
            previous = pixels
            time.sleep(0.25)
        raise AssertionError("dialog did not settle in " + name)

    with subprocess.Popen(["wine", runtime / "python.exe", Path(observer).resolve()],
                          cwd=work, stdout=subprocess.PIPE) as game:
        window = subprocess.check_output(
            ["xdotool", "search", "--sync", "--onlyvisible", "--name", "^Bulanci$"],
            timeout=24, text=True).splitlines()[0]
        time.sleep(6)
        # Create a local match and select one player on this computer.
        for point in [(286, 112), (288, 196), (288, 316), (308, 528)]:
            click(*point)
        click(674, 272)
        capture("initial")
        click(556, 284)
        capture("preview")
        if exercise:
            exercise(window, mouse, click, capture)
        click(546, 338)  # Cancel
        click(670, 272)
        capture("cancelled")
        click(432, 284)
        capture("changed")
        click(446, 338)  # OK
        click(670, 272)
        capture("accepted")
        click(546, 338)
        trace, _ = game.communicate(timeout=15)
        if game.returncode:
            raise RuntimeError("Frida observer failed")
        (work / "trace").write_bytes(trace)


def main():
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf

    runtime = Path(os.getenv("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida")).resolve()
    reference = leaf.reference_image()
    original = leaf.original(ENTRY, 0x402490 - ENTRY)
    obj = leaf.compile_unit(ROOT / "src/bulanci/CBulanci.cpp")
    _, code = leaf.function(obj, ENTRY, SYMBOL, TARGETS)
    if len(code) != len(original) or reference.count(original) != 1:
        raise ValueError("unexpected setup dialog extent")
    env = dict(os.environ, WINEPREFIX=str(runtime / "wine"), WINEDEBUG="-all",
               LIBGL_ALWAYS_SOFTWARE="1")
    with tempfile.TemporaryDirectory() as temp:
        ref, test = Path(temp) / "reference", Path(temp) / "rebuilt"
        for work, image in [(ref, reference), (test, reference.replace(original, code))]:
            work.mkdir()
            (work / "bulanci.exe").write_bytes(image)
            subprocess.run(["flock", "-o", runtime / "trace.lock", "xvfb-run", "-a",
                            "-s", "-screen 0 1024x768x16", sys.executable, __file__,
                            str(work), str(runtime)], check=True, env=env)
        events = json.loads((ref / "trace").read_bytes())
        if events != json.loads((test / "trace").read_bytes()):
            raise AssertionError("different setup dialog traces")
        for key, expected in [("entry", [0, 0, -20]), ("modal", [0x8003, 0x8002, 0x8003]),
                              ("saved", [0, -20, -20])]:
            if [event[key] for event in events if key in event] != expected:
                raise AssertionError((key, events))
        frames = set()
        for name in ("initial", "preview", "cancelled", "changed", "accepted"):
            pixels = (ref / name).read_bytes()
            actual = (test / name).read_bytes()
            if len(pixels) != 290 * 140 * 3 or pixels != actual:
                diff = [i // 3 for i, pair in enumerate(zip(pixels, actual)) if pair[0] != pair[1]]
                raise AssertionError((name, len(pixels), len(actual), len(set(diff)),
                                      "first pixel", divmod(diff[0], 290) if diff else None))
            frames.add(pixels)
        if len(frames) < 3:
            raise AssertionError("did not see all three slider positions")
        print("Setup dialog traces and five settled frames agree")


if __name__ == "__main__":
    if os.name == "nt":
        observe()
    elif len(sys.argv) == 3:
        replay(Path(sys.argv[1]), Path(sys.argv[2]))
    else:
        main()
