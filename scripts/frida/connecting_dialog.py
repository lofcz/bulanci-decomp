"""Compare the waiting dialog before and after a simulated peer becomes ready.

Run python scripts/frida/connecting_dialog.py with the Wine and Frida runtime
from trace_leaf.sh, xdotool and ImageMagick. Add --native after running
scripts/build_game.py to compare the linked game too. No external peer is needed.
"""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time


ROOT = Path(__file__).resolve().parents[2]
METHODS = {
    "ready": (0x4125F0, "?AllPeersInState@CGame@@QBE_NW4State@GamePeer@@@Z"),
    "cursor": (0x424610, "?Draw@CGunMouse@@UAEXXZ"),
    "setup": (0x402290, "?ShowSetupDialog@CBulanci@@QAEXPAVCDSView@@@Z"),
    "show": (0x4137B0, "?ShowConnectingDialog@CGame@@QAEXXZ"),
    "poll": (0x416030, "?OnTimer@CGame@@UAEXI@Z"),
    "dispatch": (0x415290, "?ProcessNetworkMessage@CGame@@QAEXKPBXK@Z"),
    "receive": (0x43AB70, "?Receive@CDSDirectPlay@@QAEJPAKPAX0@Z"),
    "post": (0x42F390, "?PostEvent@IDSEventHandler@@QAE_NW4Category@CDSEventRecord@@GII@Z"),
    "free": (0x42F720, "?Free@CDSAllocator@@QAEXPAX@Z"),
    "allocator": (0x4B7C94, "?dsAllocator@@3VCDSAllocator@@A"),
}

AGENT = """
const addresses = ADDRESSES;
const at = name => Process.mainModule.base.add(addresses[name] - 0x400000);
const method = (name, result, ...args) =>
    new NativeFunction(at(name), result, ['pointer', ...args], {abi: 'thiscall', traps: 'all'});
const ready = method('ready', 'bool', 'uchar');
const show = method('show', 'void');
const poll = method('poll', 'void', 'uint');
const release = method('free', 'void', 'pointer');
const peer = Memory.alloc(4);
let game = null;
let step = 0;
let dispatching = false;
let pending = null;

// Keep the game offline. Only DirectPlay's receive boundary is simulated.
// The timer owns receive-buffer growth and invokes the game's packet handler.
Interceptor.replace(at('receive'), new NativeCallback((self, from, data, size) => {
    if (!self.equals(peer) || pending === null)
        return 0x887700be | 0;
    if (size.readU32() < pending.length) {
        size.writeU32(pending.length);
        send({resize: pending.length});
        return 0x8877001e | 0;
    }
    from.writeU32(1);
    data.writeByteArray(pending);
    size.writeU32(pending.length);
    pending = null;
    return 0;
}, 'int', ['pointer', 'pointer', 'pointer', 'pointer'], 'thiscall'));

const cursorDraw = Interceptor.attach(at('cursor'), {
    onEnter() {
        cursorDraw.detach();
        send('menu');
    }
});

// Run the real modal loop on the UI thread after leaving local setup.
Interceptor.attach(at('setup'), {
    onEnter() {
        this.game = this.context.ecx.add(0x284);
        send('setup');
    },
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
Interceptor.attach(at('dispatch'), {
    onEnter(args) {
        dispatching = game !== null && this.context.ecx.equals(game);
        if (dispatching)
            send({packet: [args[0].toInt32(), ...new Uint8Array(args[1].readByteArray(args[2].toInt32()))]});
    },
    onLeave() { dispatching = false; }
});
Interceptor.attach(at('post'), {
    onEnter(args) {
        if (dispatching)
            send({posted: [step, args[0].toInt32(), args[1].toInt32()]});
    }
});
rpc.exports = {
    update() {
        if (!game || game.add(0x1f4).readPointer().isNull())
            throw Error('No active modal child');
        const owner = game;
        const provider = owner.add(0x1dc);
        const buffer = owner.add(0x1e0);
        const capacity = owner.add(0x1e4);
        if (!provider.readPointer().isNull())
            throw Error('Expected local play');
        const oldBuffer = buffer.readPointer();
        const oldCapacity = capacity.readU32();
        try {
            provider.writePointer(peer);
            buffer.writePointer(ptr(0));
            capacity.writeU32(0);
            pending = [8, 1, ++step];
            poll(owner.add(4), 0);
            if (pending !== null || capacity.readU32() !== 3)
                throw Error('Message was not consumed');
            poll(owner.add(4), 0); // An empty poll must leave the dialog alone.
        } finally {
            provider.writePointer(ptr(0));
            const allocated = buffer.readPointer();
            buffer.writePointer(oldBuffer);
            capacity.writeU32(oldCapacity);
            if (!allocated.isNull()) release(at('allocator'), allocated);
        }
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
        if event in ("menu", "setup"):
            Path(event).touch()
            return
        print(json.dumps(event), flush=True)
        if "waiting" in event:
            Path("waiting").touch()
        if "ready" in event:
            Path("closed").touch()

    work = Path.cwd()
    pid = frida.spawn([str(work / "bulanci.exe")], cwd=str(work))
    try:
        session = frida.attach(pid)
        script = session.create_script(AGENT.replace("ADDRESSES", (work / "addresses.json").read_text()))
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
        await_file(work / "menu")
        time.sleep(1)
        # Enter local play, choose one player, open setup and cancel.
        def click(x, y):
            mouse("mousemove", "--window", window, x, y)
            time.sleep(0.21)
            mouse("mousedown", 1)
            time.sleep(0.16)
            mouse("mouseup", 1)
            time.sleep(0.55)
        for x, y in [(286, 112), (288, 196), (288, 316), (308, 528), (674, 272)]:
            click(x, y)
        await_file(work / "setup")
        click(546, 338)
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


def rebuild(leaf, reference):
    """Relocate the current CGame methods used by the receive and readiness paths."""
    obj = leaf.compile_unit(ROOT / "src/bulanci/CGame.cpp")
    manifest = ROOT / "config/bulanci/matches.jsonl"
    records = [json.loads(line) for line in manifest.read_text().splitlines()]
    bindings = {r["symbol"]: int(r["va"], 16) for r in records}
    for record in records:
        if record["source"] == "src/bulanci/CGame.cpp":
            bindings.update(record["bindings"])
    # Retail targets outside the set of byte-matched CGame dependencies.
    bindings.update({
        "__ehhandler$" + METHODS["dispatch"][1]: 0x476A59,
        "__ehhandler$" + METHODS["poll"][1]: 0x476AC0,
        "??0CDsString@@QAE@XZ": 0x409010,
        "?ReceivePlayerState@CGaming@@QAEXEEABUPoint@IDSImage@@@Z": 0x4209F0,
        "?modalView@CDSView@@1PAV1@A": 0x4B3B8C,
        "_bonusKeySequences": 0x4AEF78,
        "?gameTexts@@3VCDSStaticTexts@@A": 0x4AFBB4,
        METHODS["dispatch"][1]: METHODS["dispatch"][0],
    })
    rebuilt = reference
    for name, next_entry in (("ready", 0x412640), ("dispatch", 0x415EF0), ("poll", 0x416480)):
        entry, symbol = METHODS[name]
        _, code = leaf.function(obj, entry, symbol, bindings)
        if entry + len(code) > next_entry:
            raise ValueError(f"{name} exceeds the original code and padding")
        original = leaf.original(entry, len(code))
        if rebuilt.count(original) != 1 or (name == "ready" and len(code) != 65):
            raise ValueError("Unexpected extent for " + name)
        rebuilt = rebuilt.replace(original, code, 1)
    return rebuilt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true", help="Also test build/native/bulanci.exe")
    args = parser.parse_args()
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf

    runtime = Path(os.getenv("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida")).resolve()
    reference = leaf.reference_image()
    env = dict(os.environ, WINEPREFIX=str(runtime / "wine"), WINEDEBUG="-all",
               LIBGL_ALWAYS_SOFTWARE="1")
    expected = [{"waiting": True}, {"resize": 3}, {"packet": [1, 8, 1, 1]},
                {"resize": 3}, {"packet": [1, 8, 1, 2]},
                {"posted": [2, 0x100, 0x8002]}, {"ready": True, "cleared": True}]
    addresses = {name: va for name, (va, _) in METHODS.items()}
    cases = [("reference", reference, addresses), ("rebuilt", rebuild(leaf, reference), addresses)]
    if args.native:
        output = ROOT / "build/native"
        symbols = {}
        for line in (output / "bulanci.map").read_text(encoding="latin1").splitlines():
            fields = line.split()
            if len(fields) > 2 and ":" in fields[0] and fields[1].startswith(("?", "_")):
                symbols[fields[1]] = int(fields[2], 16)
        linked = {name: symbols[symbol] for name, (_, symbol) in METHODS.items()}
        cases.append(("native", (output / "bulanci.exe").read_bytes(), linked))
    with tempfile.TemporaryDirectory() as temp:
        baseline = None
        for name, image, locations in cases:
            work = Path(temp) / name
            work.mkdir()
            (work / "bulanci.exe").write_bytes(image)
            (work / "addresses.json").write_text(json.dumps(locations))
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
    print("Connecting dialog traces and three settled frames agree for", ", ".join(case[0] for case in cases))


if __name__ == "__main__":
    if os.name == "nt":
        observe()
    elif len(sys.argv) == 3:
        replay(Path(sys.argv[1]), Path(sys.argv[2]))
    else:
        main()
