"""Replay the setup slider in the reference and the unmodified VC8 game.

Run python scripts/frida/scroll_input.py after scripts/build_game.py.
Both EXEs use fresh copies of the Wine prefix from trace_leaf.sh.
Real mouse input selects both arrows, both pages and the thumb.
"""

import argparse
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile

if os.name == "nt":
    # The embedded runtime omits the script directory from its import path.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
import setup_dialog


ROOT = Path(__file__).resolve().parents[2]
SITES = {
    "setup": (0x402290, setup_dialog.SYMBOL),
    "down": (0x407460, "?OnMouseDown@CScrollBar@@UAEXPBUPoint@IDSImage@@G@Z"),
    "up": (0x4074c0, "?OnMouseUp@CScrollBar@@UAEXPBUPoint@IDSImage@@G@Z"),
    "preview": (0x4223e0, "?SetChannelBalance@CDSAudioPlayer@@SAXH@Z"),
    "capture": (0x4b3b94, "?mouseCapture@CDSView@@1PAV1@A"),
}
FRAMES = ("initial", "preview", "decrement", "increment", "center", "held-right",
          "held-left", "released", "cancelled", "changed", "accepted")
AGENT = """
const site = OFFSETS;
const at = name => Process.mainModule.base.add(site[name]);
let open = false, count = 0;
Interceptor.attach(at("setup"), {
    onEnter() {
        open = true;
        this.pan = this.context.ecx.add(0x2fe);
        send({entry:this.pan.readS32()});
    },
    onLeave() {
        open = false;
        send({saved:this.pan.readS32(), count:++count});
    }
});
Interceptor.attach(at("preview"), {
    onEnter(args) { if (open) send({preview:args[0].toInt32()}); }
});
for (const action of ["down", "up"]) {
    Interceptor.attach(at(action), {
        onEnter() { this.bar = this.context.ecx; },
        onLeave() {
            if (!open) return;
            const bar = this.bar;
            send({action, part:bar.add(0xc0).readS32(), value:bar.add(0xb0).readS32(),
                  state:bar.add(0xa4).readU8() & 63,
                  captured:at("capture").readPointer().equals(bar)});
        }
    });
}
"""


def observe():
    import winreg

    if not Path("../private-prefix").is_file():
        raise RuntimeError("Run via the isolated Wine launcher")
    with winreg.CreateKeyEx(winreg.HKEY_LOCAL_MACHINE, r"Software\SleepTeam\Bulanci", 0,
                            winreg.KEY_WRITE | winreg.KEY_WOW64_32KEY) as key:
        winreg.SetValueEx(key, "Windowed", 0, winreg.REG_DWORD, 1)
        try:
            winreg.DeleteValue(key, "Config")
        except FileNotFoundError:
            pass
    temp = Path.cwd() / "temp"
    temp.mkdir()
    os.environ.update(TEMP=str(temp), TMP=str(temp))
    setup_dialog.observe(AGENT.replace("OFFSETS", Path("offsets.json").read_text()))


def exercise(window, mouse, click, capture):
    # Preview was a page forward. Undo the two single steps, then page back
    # to the center so the thumb can be dragged beyond both ends of the bar.
    for x, name in [(381, "decrement"), (613, "increment"), (432, "center")]:
        click(x, 284)
        capture(name)
    mouse("mousemove", "--window", window, 497, 284, "sleep", 0.25, "mousedown", 1)
    for x, name in [(710, "held-right"), (290, "held-left")]:
        mouse("sleep", 0.35, "mousemove", "--window", window, x, 160)
        capture(name, park=False)
    mouse("mouseup", 1)
    capture("released")


def linked_offsets(image, path):
    table = path.read_text(encoding="latin1")
    pe, = struct.unpack_from("<I", image, 60)
    timestamp, = struct.unpack_from("<I", image, pe + 8)
    stamp = re.search(r"Timestamp is ([0-9a-fA-F]+)", table)
    if not stamp or int(stamp[1], 16) != timestamp:
        raise ValueError("the linker map and executable have different timestamps")
    base = int(re.search(r"Preferred load address is ([0-9a-fA-F]+)", table)[1], 16)
    symbols = {}
    for line in table.splitlines():
        fields = line.split()
        if len(fields) >= 4 and ":" in fields[0] and fields[1].startswith("?"):
            symbols[fields[1]] = int(fields[2], 16) - base
    return {key: symbols[symbol] for key, (_, symbol) in SITES.items()}


def run(name, image, offsets, runtime, output):
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        work = root / name
        work.mkdir()
        (work / "bulanci.exe").write_bytes(image)
        (work / "offsets.json").write_text(json.dumps(offsets))
        subprocess.run(["cp", "-a", "--reflink=auto", runtime / "wine", root / "wine"], check=True)
        (root / "private-prefix").touch()
        env = dict(os.environ, WINEPREFIX=str(root / "wine"), WINEDEBUG="-all",
                   LIBGL_ALWAYS_SOFTWARE="1")
        try:
            subprocess.run(["xvfb-run", "-a", "-s", "-screen 0 1024x768x16 -nocursor",
                            sys.executable, __file__, "--drive", work, runtime], check=True, env=env)
        finally:
            subprocess.run(["wineserver", "-k"], env=env, timeout=10)
            subprocess.run(["wineserver", "-w"], env=env, timeout=15)
        events = json.loads((work / "trace").read_bytes())
        frames = {key: (work / key).read_bytes() for key in FRAMES}
        if output:
            target = output / name
            target.mkdir(parents=True, exist_ok=True)
            (target / "trace.json").write_text(json.dumps(events, indent=2))
            for key, pixels in frames.items():
                (target / (key + ".rgb")).write_bytes(pixels)
        return events, frames


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, default=ROOT / "build/native/bulanci.exe")
    parser.add_argument("--map", type=Path)
    parser.add_argument("--frames", type=Path)
    args = parser.parse_args()
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf

    runtime = Path(os.getenv("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida")).resolve()
    native = args.native.read_bytes()
    linked = linked_offsets(native, args.map or args.native.with_suffix(".map"))
    original = {key: va - 0x400000 for key, (va, _) in SITES.items()}
    events, frames = run("reference", leaf.reference_image(), original, runtime, args.frames)
    actual, displayed = run("native", native, linked, runtime, args.frames)
    if actual != events:
        raise AssertionError(("different scrollbar events", events, actual))
    presses = [e for e in events if e.get("action") == "down"]
    if [e["part"] for e in presses] != [4, 1, 5, 2, 3, 2]:
        raise AssertionError(("unexpected scrollbar parts", presses))
    if any(e["captured"] != (e["part"] in (1, 3, 5)) for e in presses):
        raise AssertionError(("wrong capture on press", presses))
    releases = [e for e in events if e.get("action") == "up"]
    if len(releases) != len(presses) or any(e["captured"] or e["part"] for e in releases):
        raise AssertionError(("incomplete scrollbar release", releases))
    if not {-50, 50}.issubset(e["preview"] for e in events if "preview" in e):
        raise AssertionError(("drag did not cover both ends", events))
    if [e["saved"] for e in events if "saved" in e] != [0, -20, -20]:
        raise AssertionError(("wrong balance after cancellation or acceptance", events))
    for key in FRAMES:
        expected, got = frames[key], displayed[key]
        if len(expected) != 290 * 140 * 3 or len(got) != len(expected):
            raise AssertionError("unexpected dialog size at " + key)
        if expected != got:
            first = next(i for i, pair in enumerate(zip(expected, got)) if pair[0] != pair[1])
            y, x = divmod(first // 3, 290)
            raise AssertionError(f"{key} first changed dialog pixel at ({x}, {y})")
    stride = 290 * 3
    labels = {key: pixels[15 * stride:40 * stride] for key, pixels in frames.items()}
    bars = {key: pixels[42 * stride:59 * stride] for key, pixels in frames.items()}
    if len(set(labels.values())) < 6 or len(set(bars.values())) < 6:
        raise AssertionError("missing visible balance or slider positions")
    if labels["held-left"] != labels["released"] or bars["held-left"] == bars["released"]:
        raise AssertionError("thumb release must change the pressed image and preserve the balance")
    print(f"Both arrows, both pages, thumb drag, capture, release and {len(FRAMES)} frames agree.")


if __name__ == "__main__":
    if os.name == "nt":
        observe()
    elif sys.argv[1:2] == ["--drive"]:
        setup_dialog.replay(Path(sys.argv[2]), Path(sys.argv[3]), __file__, exercise)
    else:
        main()
