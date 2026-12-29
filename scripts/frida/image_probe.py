"""Shared VC8 and Frida launcher for image codec tests."""

import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
import queue
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def build(leaf, work, name, unit, methods, *, adapter=None, jobs=3):
    import check_matches
    import library_build as library

    tools = leaf.MAIN_REPO_ROOT / "tools"
    vc = tools / "msvc8"
    units = ["CDSAllocator", "CDSBlit", "CDSObject", "CDSRect", "CDSPtrSlotVec",
             "CDSImage", "CDynPtrArray", "CDSRasterBlit"]
    if unit not in units:
        units.append(unit)
    files = [ROOT / f"src/bulanci/{name}.cpp" for name in units]
    packages = library.CLIENTS.get(unit, ())
    files += [ROOT / path for path in sorted(library.sources()) if Path(path).parent.name in packages]

    def compile_file(path):
        target = work / (path.stem + ".obj")
        target.write_bytes(leaf.compile_unit(path))
        return target.name

    # Keep the adapter small. Stream and resource vtables need only these getters and cleanup paths.
    # Look up the current owner by PE address as the interfaces are split out
    # of their concrete implementations.
    methods = (*methods, 0x47c770, 0x47c9d0, 0x47c9f0, 0x401600, 0x401620,
               0x4011f0, 0x47d100, 0x409470, 0x409480, 0x434250)
    bodies = {va: [] for va in methods}
    for path in (ROOT / "src/bulanci").glob("*.cpp"):
        markers = check_matches.markers(path)
        for va in markers.keys() & bodies.keys():
            bodies[va].extend(markers[va])
    registry = (ROOT / "src/bulanci/CDSClassRegistry.cpp").read_text()
    support = [registry.split("// !FUNC 0x0042ef00 BEGIN")[0], '#include "IDSStream.h"', '#include "CDSResInfo.h"']
    for va, matches in bodies.items():
        if len(matches) != 1:
            raise ValueError(f"expected one definition of {va:#x}, found {len(matches)}")
        support.append(matches[0])
    (work / "interfaces.cpp").write_text("\n".join(support))
    files.append(work / "interfaces.cpp")
    with concurrent.futures.ThreadPoolExecutor(jobs) as pool:
        objects = list(pool.map(compile_file, files))
    with tempfile.TemporaryDirectory() as tmp:
        includes = [library.prepare(pkg, Path(tmp)) for pkg in packages]
        includes += [ROOT / "include", ROOT / "include/bulanci",
                    vc / "Include", vc / "PlatformSDK/Include", tools]
        command = ["wine", str(vc / "Bin/cl.exe"), "/nologo", "/c", *leaf.compiler_flags(unit),
                   *("/I" + leaf.winpath(path) for path in includes), "/Fo" + name + ".obj",
                   leaf.winpath(adapter or HERE / f"{name}.cpp")]
        env = {k: v for k, v in os.environ.items() if k not in ("INCLUDE", "CL", "_CL_")}
        subprocess.run(command, cwd=work, env=env, check=True)
    subprocess.run(["wine", str(vc / "Bin/link.exe"), "/nologo", "/dll", "/opt:ref",
                    "/libpath:" + leaf.winpath(vc / "Lib"), f"/out:{name}.dll",
                    *objects, f"{name}.obj", "kernel32.lib"], cwd=work, check=True)


def probe(name, pixel_size):
    import frida
    game = Path.cwd() / "bulanci.exe"
    if hashlib.sha256(game.read_bytes()).hexdigest() != "2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39":
        raise ValueError("wrong reference build")
    events = queue.Queue()
    pid = frida.spawn([str(game)], cwd=str(game.parent))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda reason, *_: events.put(({"type": reason}, None)))
        js = (HERE / f"{name}.js").read_text()
        script = session.create_script("const dllPath = " + json.dumps(str(game.with_name(f"{name}.dll"))) + ";\n" + js)
        script.on("message", lambda event, data: events.put((event, data)))
        script.load()
        frida.resume(pid)
        event, frame = events.get(timeout=90)
        if event["type"] != "send" or not frame:
            raise RuntimeError(event.get("stack", event))
        info = event["payload"]
        if len(frame) != info["width"] * info["height"] * pixel_size:
            raise RuntimeError("incomplete image")
        (game.parent / "frame.raw").write_bytes(frame)
        (game.parent / "frame.json").write_text(json.dumps(info, indent=2))
        print(json.dumps(info), flush=True)
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def run(script, unit, pixel_size, methods=None, prepare=None):
    entry = Path(script).resolve()
    name = entry.stem
    if os.name == "nt" and sys.argv[1:] == ["--probe"]:
        probe(name, pixel_size)
        return
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf
    os.environ.setdefault("WINEDEBUG", "-all")
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        build(leaf, work, name, unit, methods or (), jobs=2)
        original = leaf.reference_image()
        (work / "bulanci.exe").write_bytes(original)
        if prepare:
            prepare(original, work)
        env = dict(os.environ, WINEPREFIX=str(runtime / "wine"), LIBGL_ALWAYS_SOFTWARE="1")
        subprocess.run(["flock", "-o", str(runtime / "trace.lock"), "xvfb-run", "-a", "-s",
                        "-screen 0 1024x768x16", "wine", str(runtime / "python.exe"), "-B",
                        leaf.winpath(entry), "--probe"], cwd=work, check=True, env=env)
        output = ROOT / "build/verify"
        output.mkdir(parents=True, exist_ok=True)
        for suffix in ("raw", "json"):
            (output / f"{name.removesuffix('_codec')}-frame.{suffix}").write_bytes((work / f"frame.{suffix}").read_bytes())
