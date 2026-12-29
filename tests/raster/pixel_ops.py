"""Compare all 14 pixel kernels and their image consumers in the two x86 games.

Run python tests/raster/pixel_ops.py [build/native] after build_game.py.
Uses the Windows Python/Frida runtime from tests/raster/test.sh --live.
"""

import json
import os
from pathlib import Path
import queue
import re
import struct
import subprocess
import sys
import tempfile


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def observe():
    import frida

    messages = queue.Queue()
    # All tested methods only need the loaded image and caller-owned buffers.
    # Leave the main thread suspended so neither game starts a display or audio.
    pid = frida.spawn([str(Path.cwd() / "bulanci.exe")], cwd=str(Path.cwd()))
    try:
        session = frida.attach(pid)
        source = "const layout = " + Path("layout.json").read_text() + ";\n"
        script = session.create_script(source + (HERE / "pixel_ops.js").read_text())
        script.on("message", lambda event, data: messages.put((event, data)))
        script.load()
        event, data = messages.get(timeout=90)
        if event["type"] != "send":
            raise RuntimeError(event.get("stack", event))
        counts = event["payload"]
        if counts != {"rawCases": 47584, "imageCases": 374} or len(data) != 4 * (2 * 47584 + 3 * 374):
            raise ValueError(f"Incomplete pixel coverage: {counts}")
        print(event["payload"], flush=True)
        Path("pixels.bin").write_bytes(data)
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def addresses(build, native):
    from eh.coff import parse
    from eh.funcinfo import PEReader
    from font_render import METHODS

    table = (build / "bulanci.map").read_text(encoding="latin1")
    header, = struct.unpack_from("<I", native, 60)
    stamp, = struct.unpack_from("<I", native, header + 8)
    if int(re.search(r"Timestamp is ([0-9a-fA-F]+)", table)[1], 16) != stamp:
        raise ValueError("Executable and map timestamps differ")
    names = {p[1]: int(p[2], 16) for line in table.splitlines()
             if len(p := line.split()) >= 5 and p[3] == "f" and p[-1] == "CDSImage.obj"}
    pe = PEReader(native)
    obj = parse((build / "CDSImage.obj").read_bytes())
    retail, linked = {}, {}
    # Resolve each entry independently of the dispatch arrays used by IDSImage.
    for raw, prefix in METHODS["CDSImage"].items():
        if "@PixelOps@@" in prefix:
            action, unit, arg = re.match(r"\?\?\$(Read|Write)(Packed|Bytes)@\$0(\d)", prefix).groups()
            bits = (int(arg) + 1) * (8 if unit == "Bytes" else 1)
            key = action + str(bits)
        elif prefix.split("@")[0] in ("?ReadPixel", "?WritePixel", "?ReadColor", "?WriteColor"):
            key = prefix[1:].split("@")[0]
        else:
            continue
        name, = (s for s in names if s.startswith(prefix))
        va = names[name]
        if "@PixelOps@@" in prefix:
            symbol = obj.symbol(name)
            section = obj.sections[symbol.section]
            if (symbol.value or section.relocations
                    or pe.read(va, section.size, code=True) != section.data):
                raise ValueError(f"{name} differs from the compiled unit")
        retail[key], linked[key] = int(raw, 16), va
    return retail, linked


def main():
    sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "scripts/frida")]
    import match_leaf as leaf

    build = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "build/native"
    native = (build / "bulanci.exe").read_bytes()
    retail, linked = addresses(build, native)
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida")).resolve()
    env = dict(os.environ, WINEDEBUG="-all", WINEPREFIX=str(runtime / "wine"), LIBGL_ALWAYS_SOFTWARE="1")
    results = []
    for label, game, layout in (("retail", leaf.reference_image(), retail), ("linked", native, linked)):
        with tempfile.TemporaryDirectory() as temp:
            work = Path(temp)
            (work / "bulanci.exe").write_bytes(game)
            (work / "layout.json").write_text(json.dumps(layout))
            print(label, flush=True)
            subprocess.run(["flock", "-o", runtime / "trace.lock", "xvfb-run", "-a", "wine",
                            runtime / "python.exe", "-B", leaf.winpath(Path(__file__))],
                           cwd=work, env=env, check=True)
            results.append((work / "pixels.bin").read_bytes())
    if results[0] != results[1]:
        raise AssertionError("Retail and linked pixel results differ")
    print("All 14 pixel kernels and 4 image accessors agree with retail and the scalar checks.")


if __name__ == "__main__":
    observe() if os.name == "nt" else main()
