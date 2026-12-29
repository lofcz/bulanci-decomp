"""Compare the waiting dialog before and after a simulated peer becomes ready.

Run python scripts/frida/connecting_dialog.py with the Wine and Frida runtime
from trace_leaf.sh, xdotool and ImageMagick. No external peer is needed.
"""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time


ROOT = Path(__file__).resolve().parents[2]
ENTRY = 0x4125F0
SYMBOL = "?AllSlotsHaveState@CGame@@QBE_NE@Z"

AGENT = """
const at = va => Process.mainModule.base.add(va - 0x400000);
const method = (va, result, ...args) =>
    new NativeFunction(at(va), result, ['pointer', ...args], {abi: 'thiscall', traps: 'all'});
const ready = method(0x4125f0, 'bool', 'uchar');
const show = method(0x4137b0, 'void');
const deliver = method(0x415290, 'void', 'uint', 'pointer', 'uint');
const packet = Memory.alloc(3);
let game = null;
let step = 0;

// Run the real modal loop on the UI thread after leaving local setup.
Interceptor.attach(at(0x402290), {
    onEnter() { this.game = this.context.ecx.add(0x284); },
    onLeave() {
        game = this.game;
        const fields = [0xda, 0x16f, 0x17c].map(offset => game.add(offset));
        const original = fields.map(p => p.readU8());
        [2, 2, 1].forEach((value, i) => fields[i].writeU8(value));
        try {
            const waiting = !ready(game, 2);
            send({waiting});
            if (waiting) show(game);
            send({ready: !!ready(game, 2), cleared: game.add(0x1f4).readPointer().isNull()});
        } finally {
            original.forEach((value, i) => fields[i].writeU8(value));
            game = null;
        }
    }
});
Interceptor.attach(at(0x42f390), {
    onEnter(args) {
        if (game && this.returnAddress.equals(at(0x415af7)))
            send({posted: [step, args[0].toInt32(), args[1].toInt32()]});
    }
});
rpc.exports = {
    update() {
        if (!game || game.add(0x1f4).readPointer().isNull())
            throw Error('No active modal child');
        packet.writeByteArray([8, 1, ++step]);
        deliver(game, 1, packet, 3);
    }
};
"""


def await_file(path, timeout=30):
    deadline = time.monotonic() + timeout
    while not path.exists():
        if time.monotonic() >= deadline:
            raise TimeoutError(path.name)
        time.sleep(0.05)


def observe():
    import frida

    def receive(message, _):
        if message["type"] != "send":
            print(message, file=sys.stderr)
            return
        event = message["payload"]
        print(json.dumps(event), flush=True)
        if "waiting" in event:
            Path("waiting").touch()
        if "ready" in event:
            Path("closed").touch()

    work = Path.cwd()
    pid = frida.spawn([str(work / "bulanci.exe")], cwd=str(work))
    try:
        session = frida.attach(pid)
        script = session.create_script(AGENT)
        script.on("message", receive)
        script.load()
        frida.resume(pid)
        for i in (1, 2):
            await_file(Path("packet%d" % i), 60)
            script.exports_sync.update()
            Path("sent%d" % i).touch()
        await_file(Path("finished"))
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def replay(work, runtime):
    def mouse(*args):
        subprocess.run(["xdotool", *map(str, args)], check=True)

    def capture(name):
        previous = None
        for _ in range(12):
            time.sleep(0.25)
            pixels = subprocess.check_output([
                "import", "-window", window, "-crop", "245x76+277+262",
                "+repage", "-depth", "8", "rgb:-"])
            if previous == pixels and len(pixels) == 245 * 76 * 3:
                (work / name).write_bytes(pixels)
                return
            previous = pixels
        raise AssertionError("Unstable frame " + name)

    with (work / "trace").open("wb") as out, subprocess.Popen(
            ["wine", runtime / "python.exe", Path(__file__).resolve()],
            cwd=work, stdout=out) as observer:
        window = subprocess.check_output(
            ["xdotool", "search", "--sync", "--onlyvisible", "--name", "^Bulanci$"],
            text=True, timeout=100).splitlines()[0]
        time.sleep(6)
        # Enter local play, choose one player, open setup and cancel.
        for x, y in [(286, 112), (288, 196), (288, 316), (308, 528), (674, 272), (546, 338)]:
            mouse("mousemove", "--window", window, x, y)
            time.sleep(0.21)
            mouse("mousedown", 1)
            time.sleep(0.16)
            mouse("mouseup", 1)
            time.sleep(0.36)
        mouse("mousemove", "--window", window, 164, 160)
        await_file(work / "waiting")
        time.sleep(2.3)
        capture("initial")
        for i, name in enumerate(("pending", "dismissed"), 1):
            (work / ("packet%d" % i)).touch()
            await_file(work / ("sent%d" % i))
            if i == 2:
                await_file(work / "closed")
            capture(name)
        (work / "finished").touch()
        if observer.wait(timeout=30):
            raise RuntimeError("Frida observer failed")


def main():
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf

    runtime = Path(os.getenv("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida")).resolve()
    reference = leaf.reference_image()
    original = leaf.original(ENTRY, 65)
    obj = leaf.compile_unit(ROOT / "src/bulanci/CGame.cpp")
    _, code = leaf.function(obj, ENTRY, SYMBOL, {})
    if len(code) != len(original) or reference.count(original) != 1:
        raise ValueError("Unexpected AllSlotsHaveState extent")
    env = dict(os.environ, WINEPREFIX=str(runtime / "wine"), WINEDEBUG="-all",
               LIBGL_ALWAYS_SOFTWARE="1")
    expected = [{"waiting": True}, {"posted": [2, 0x100, 0x8002]}, {"ready": True, "cleared": True}]
    with tempfile.TemporaryDirectory() as temp:
        baseline = None
        for name, image in [("reference", reference), ("rebuilt", reference.replace(original, code))]:
            work = Path(temp) / name
            work.mkdir()
            (work / "bulanci.exe").write_bytes(image)
            subprocess.run(["flock", "-o", runtime / "trace.lock", "xvfb-run", "-a",
                            "-s", "-screen 0 1024x768x16", sys.executable, __file__,
                            str(work), str(runtime)], check=True, env=env)
            events = [json.loads(line) for line in (work / "trace").read_text().splitlines()]
            if events != expected:
                raise AssertionError((name, events))
            frames = [(work / key).read_bytes() for key in ("initial", "pending", "dismissed")]
            if frames[0] != frames[1] or frames[1] == frames[2]:
                raise AssertionError(name + " failed to retain or dismiss the dialog")
            if baseline is not None and frames != baseline:
                raise AssertionError("Connecting dialog pixels differ")
            baseline = frames
    print("Connecting dialog traces and three settled frames agree")


if __name__ == "__main__":
    if os.name == "nt":
        observe()
    elif len(sys.argv) == 3:
        replay(Path(sys.argv[1]), Path(sys.argv[2]))
    else:
        main()
