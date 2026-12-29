"""Compare tied training scores and rendered rows with the VC8 CScore constructor.

Run python scripts/frida/score_rows.py with the pause_dialog.py Wine runtime,
Xvfb, xdotool and ImageMagick. Only disposable local game copies are used.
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
ENTRY = 0x411010
SYMBOL = "??0CScore@@QAE@PAVCGame@@@Z"


def build():
    import match_leaf as leaf

    # Resolve shared symbols only when the match ledger has one unique address.
    addresses = {}
    with (ROOT / "config/bulanci/matches.jsonl").open() as ledger:
        for row in map(json.loads, ledger):
            for name, va in [(row["symbol"], row["va"]), *row["bindings"].items()]:
                addresses.setdefault(name, set()).add(int(str(va), 0))
    targets = {k: next(iter(v)) for k, v in addresses.items() if len(v) == 1}
    targets.update({
        "__ehhandler$" + SYMBOL: 0x476445,
        "??_C@_13NGMBGHCK@?$AA?$BP?$AA?$AA@": 0x481978,
        "?gameTexts@@3VCDSStaticTexts@@A": 0x4AFBB4,
        "?scoreStands@@3PAIA": 0x4AE708, "?scoreSequences@@3PAIA": 0x4AE748,
        "?scoreLeft@@3PAHA": 0x4AE788, "?scoreTop@@3PAHA": 0x4AE798,
        "?scoreColumns@@3PAHA": 0x4AEAB0, "?scoreCaptions@@3PAHA": 0x4AEAD8,
    })
    obj = leaf.compile_unit(ROOT / "src/bulanci/CScore.cpp")
    _, code = leaf.function(obj, ENTRY, SYMBOL, targets)
    image = leaf.reference_image()
    offset = image.index(leaf.original(ENTRY, 0xB3B))
    if not 0 < len(code) <= 0xB3B:
        raise ValueError("score constructor does not fit its retail extent")
    return image, image[:offset] + code + image[offset + len(code):]


AGENT = """
const at = va => Process.mainModule.base.add(va - 0x400000);
let ready = false;
Interceptor.attach(at(0x424610), {onEnter() {
    if (!ready) { ready = true; send('ready'); }
}});
Interceptor.attach(at(0x41ff90), {
    onEnter(args) { args[0].add(0xd4).writeU32(24591); },
    onLeave() { send('playing'); }
});
Interceptor.attach(at(0x409bc0), {onEnter(args) {
    const item = this.context.ecx;
    const score = item.add(0x14).readS32() - item.add(0x18).readS32();
    send([score, args[3].toInt32(), args[4].toInt32() & 255]);
}});
Interceptor.attach(at(0x411010), {onLeave() { send('score'); }});
Interceptor.attach(at(0x40e120), {onLeave() { send('closed'); }});
"""


def observe():
    import frida

    rows = []
    done = threading.Event()

    def receive(message, _):
        if message["type"] != "send":
            print(message, file=sys.stderr)
            done.set()
        elif isinstance(message["payload"], list):
            rows.append(message["payload"])
        elif message["payload"] == "closed":
            Path("closed").touch()
            done.set()
        else:
            Path(message["payload"]).touch()

    pid = frida.spawn([str(Path.cwd() / "bulanci.exe")], cwd=str(Path.cwd()))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda *_: done.set())
        script = session.create_script(AGENT)
        script.on("message", receive)
        script.load()
        frida.resume(pid)
        if not done.wait(90) or not Path("closed").exists():
            raise TimeoutError("score dismissal")
        print(json.dumps(rows))
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def replay(work, runtime):
    import match_leaf as leaf

    command = ["wine", runtime / "python.exe", leaf.winpath(Path(__file__)), "--observe"]
    with subprocess.Popen(command, cwd=work, stdout=subprocess.PIPE) as child:
        def wait_for(event):
            deadline = time.monotonic() + 55
            while not (work / event).exists():
                if child.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError("missing " + event)
                time.sleep(0.1)

        def click(x, y):
            subprocess.run(["xdotool", "mousemove", str(x), str(y), "sleep", ".22",
                            "mousedown", "1", "sleep", ".14", "mouseup", "1", "sleep", ".6"], check=True)

        wait_for("ready")
        time.sleep(0.8)
        click(527, 410)
        click(544, 741)
        click(544, 741)
        wait_for("playing")
        time.sleep(6)
        subprocess.run(["xdotool", "keydown", "Escape", "sleep", ".22", "keyup", "Escape"], check=True)
        time.sleep(2)
        click(736, 528)
        wait_for("score")
        time.sleep(2)
        # Exclude the podium animation, which has its own wall-clock phase.
        pixels = subprocess.check_output(["import", "-window", "root", "-crop", "360x200+565+395",
                                          "+repage", "-depth", "8", "rgb:-"])
        subprocess.run(["xdotool", "keydown", "Return", "sleep", ".22", "keyup", "Return"], check=True)
        output, _ = child.communicate(timeout=15)
        if child.returncode:
            raise RuntimeError("score observer failed")
        return json.loads(output), pixels


def main():
    if "--observe" in sys.argv:
        return observe()
    sys.path.insert(0, str(ROOT / "scripts"))
    runtime = Path(os.getenv("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida")).resolve()
    if "--display" not in sys.argv:
        env = dict(os.environ, WINEPREFIX=str(runtime / "wine"), WINEDEBUG="-all", LIBGL_ALWAYS_SOFTWARE="1")
        subprocess.run(["flock", "-o", runtime / "trace.lock", "xvfb-run", "-a", "-s",
                        "-screen 0 1280x1024x16", sys.executable, __file__, "--display"], env=env, check=True)
        return
    results = []
    for image in build():
        with tempfile.TemporaryDirectory() as temp:
            work = Path(temp)
            (work / "bulanci.exe").write_bytes(image)
            results.append(replay(work, runtime))
    rows, pixels = results[0]
    if len(pixels) != 360 * 200 * 3 or len(set(pixels)) < 2 or results[1] != results[0]:
        raise AssertionError(("score rows or rendering differ", rows, results[1][0]))
    if not any(a[0] == b[0] and a[1] == b[1] for a, b in zip(rows, rows[1:])):
        raise AssertionError(("training did not exercise a tie", rows))
    print("Matching score rows and board pixels", rows)


if __name__ == "__main__":
    main()
