"""Verify all nine fill operations in an isolated copy of the supplied retail build.

Run python scripts/frida/fill_probe.py on the Wine host. The last RGB565
menu frame with the test swatches is saved in build/verify/fill-frame.raw.
"""

import hashlib
import json
import os
from pathlib import Path
import queue
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent


def build(leaf, work):
    source = ROOT / "src/bulanci/CDSBlit.cpp"
    code = leaf.compile_unit(source)
    functions = [s for s, _, _ in leaf.coff_symbols(code)[1] if s.startswith("?Fill") and "@CDSBlit@@" in s]
    if len(functions) != 9:
        raise ValueError("expected nine CDSBlit fill routines")
    (work / "blit.obj").write_bytes(code)
    (work / "probe.obj").write_bytes(leaf.compile_unit(HERE / "fill_probe.cpp"))
    exports = ["/export:" + s[1:s.index("@")] + "=" + s for s in functions]
    subprocess.run(["wine", str(leaf.MAIN_REPO_ROOT / "tools/msvc8/Bin/link.exe"),
                    "/nologo", "/dll", "/noentry", "/nodefaultlib", "/opt:ref",
                    "/out:fills.dll", "probe.obj", "blit.obj", *exports], cwd=work, check=True)


def probe():
    import frida
    game = Path.cwd() / "bulanci.exe"
    if hashlib.sha256(game.read_bytes()).hexdigest() != "2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39":
        raise ValueError("wrong reference build")
    events = queue.Queue()
    pid = frida.spawn([str(game)], cwd=str(game.parent))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda reason, *_: events.put(({"type": reason}, None)))
        js = (HERE / "fill_probe.js").read_text()
        script = session.create_script("const dllPath = " + json.dumps(str(game.with_name("fills.dll"))) + ";\n" + js)
        script.on("message", lambda event, data: events.put((event, data)))
        script.load()
        frida.resume(pid)
        event, frame = events.get(timeout=90)
        if event["type"] != "send" or not frame or len(frame) != 800 * 600 * 2:
            raise RuntimeError(event.get("stack", event))
        (game.parent / "frame.raw").write_bytes(frame)
        print(json.dumps(event["payload"]), flush=True)
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def main():
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf
    os.environ.setdefault("WINEDEBUG", "-all")
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        build(leaf, work)
        (work / "bulanci.exe").write_bytes(leaf.reference_image())
        env = dict(os.environ, WINEPREFIX=str(runtime / "wine"), LIBGL_ALWAYS_SOFTWARE="1")
        subprocess.run(["flock", "-o", str(runtime / "trace.lock"), "xvfb-run", "-a", "-s",
                        "-screen 0 1024x768x16", "wine", str(runtime / "python.exe"), "-B",
                        leaf.winpath(Path(__file__)), "--probe"], cwd=work, check=True, env=env)
        frame = ROOT / "build/verify/fill-frame.raw"
        frame.parent.mkdir(exist_ok=True, parents=True)
        frame.write_bytes((work / "frame.raw").read_bytes())


if __name__ == "__main__":
    if os.name == "nt" and sys.argv[1:] == ["--probe"]:
        probe()
    else:
        main()
