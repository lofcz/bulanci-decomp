"""Verify the engine JPEG streams, rebuilt IJG codec and image conversion.

Run python scripts/frida/jpeg_codec.py on the Wine host. The game reads its
own first JPEG. All comparisons use copies, including the 770 extra cases.
The packed BGR24 frame and its dimensions are saved under build/verify.
"""

import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
import queue
import re
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def build(leaf, work):
    import library_build as library

    tools = leaf.MAIN_REPO_ROOT / "tools"
    vc = tools / "msvc8"
    units = ["CDSAllocator", "CDSBlit", "CDSObject", "CDSRect", "CDSPtrSlotVec",
             "CDSImage", "CDSJpegImage"]
    files = [ROOT / f"src/bulanci/{name}.cpp" for name in units]
    files += [ROOT / path for path in sorted(library.sources()) if path.startswith("third_party/jpeg-6b/")]

    def compile_file(path):
        target = work / (path.stem + ".obj")
        target.write_bytes(leaf.compile_unit(path))
        return target.name

    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        objects = list(pool.map(compile_file, files))

    # Keep the adapter small. Stream and resource vtables need only these getters and cleanup paths.
    methods = {
        "IDSStream": ("47c770", "47c9d0", "47c9f0"),
        "CDSFileStream": ("401600", "401620"),
        "CDSChain": ("4011f0",),
        "CDSResInfo": ("47d100", "409470", "409480"),
        "CDSResourceSign": ("434250",),
    }
    registry = (ROOT / "src/bulanci/CDSClassRegistry.cpp").read_text()
    support = [registry.split("// !FUNC 0x0042ef00 BEGIN")[0], '#include "IDSStream.h"', '#include "CDSResInfo.h"']
    for unit, addresses in methods.items():
        src = (ROOT / f"src/bulanci/{unit}.cpp").read_text()
        for va in addresses:
            marker = f"// !FUNC 0x00{va}"
            body, = re.findall(marker + r" BEGIN(.*?)" + marker + r" END", src, re.S)
            support.append(body)
    (work / "interfaces.cpp").write_text("\n".join(support))
    objects.append(compile_file(work / "interfaces.cpp"))
    with tempfile.TemporaryDirectory() as tmp:
        includes = [library.prepare(library.JPEG, Path(tmp)), ROOT / "include", ROOT / "include/bulanci",
                    vc / "Include", vc / "PlatformSDK/Include", tools]
        command = ["wine", str(vc / "Bin/cl.exe"), "/nologo", "/c", *leaf.compiler_flags("CDSJpegImage"),
                   *("/I" + leaf.winpath(path) for path in includes), leaf.winpath(HERE / "jpeg_codec.cpp")]
        env = {k: v for k, v in os.environ.items() if k not in ("INCLUDE", "CL", "_CL_")}
        subprocess.run(command, cwd=work, env=env, check=True)
    subprocess.run(["wine", str(vc / "Bin/link.exe"), "/nologo", "/dll", "/opt:ref",
                    "/libpath:" + leaf.winpath(vc / "Lib"), "/out:jpeg_codec.dll",
                    *objects, "jpeg_codec.obj", "kernel32.lib"], cwd=work, check=True)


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
        js = (HERE / "jpeg_codec.js").read_text()
        script = session.create_script("const dllPath = " + json.dumps(str(game.with_name("jpeg_codec.dll"))) + ";\n" + js)
        script.on("message", lambda event, data: events.put((event, data)))
        script.load()
        frida.resume(pid)
        event, frame = events.get(timeout=90)
        if event["type"] != "send" or not frame:
            raise RuntimeError(event.get("stack", event))
        info = event["payload"]
        if len(frame) != info["width"] * info["height"] * 3:
            raise RuntimeError("incomplete image")
        (game.parent / "frame.raw").write_bytes(frame)
        (game.parent / "frame.json").write_text(json.dumps(info, indent=2))
        print(json.dumps(info), flush=True)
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
        output = ROOT / "build/verify"
        output.mkdir(parents=True, exist_ok=True)
        for suffix in ("raw", "json"):
            (output / f"jpeg-frame.{suffix}").write_bytes((work / f"frame.{suffix}").read_bytes())


if __name__ == "__main__":
    if os.name == "nt" and sys.argv[1:] == ["--probe"]:
        probe()
    else:
        main()
