"""Shared VC8 and Frida launcher for image codec tests."""

import argparse
import concurrent.futures
import filecmp
import hashlib
import json
import os
from pathlib import Path
import queue
import shutil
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
        markers = check_matches.source_bodies(path)
        for va in markers.keys() & bodies.keys():
            bodies[va].extend(markers[va])
    registry = (ROOT / "src/bulanci/CDSClassRegistry.cpp").read_text()
    support = [registry[:registry.index("void* ClassRegEntry::InitializeByClassId(")],
               '#include "IDSStream.h"', '#include "CDSResInfo.h"', '#include "IDSVideoSource.h"']
    for va, matches in bodies.items():
        if len(matches) != 1:
            raise ValueError(f"expected one definition of {va:#x}, found {len(matches)}")
        if matches[0] not in support:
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
                    "/libpath:" + leaf.winpath(vc / "Lib"),
                    "/libpath:" + leaf.winpath(vc / "PlatformSDK/Lib"), f"/out:{name}.dll",
                    *objects, f"{name}.obj", "kernel32.lib"], cwd=work, check=True)


def linked_sites(image, linker_map, sites):
    import check_matches
    import native_registration

    locations = native_registration.symbols(image, linker_map)
    entries = check_matches.submissions()
    # Imports of image_probe.h are shared by all codec adapters.
    calls = {0x4b84f8: "?alphaBlendTable@CDSRasterBlit@@3PAFA", 0x434c20: None, 0x42bd70: None, 0x429930: None,
             0x42bc00: None, 0x42a550: None, 0x42bae0: None, **sites}
    return {va: locations[symbol or entries[va]["symbol"]] for va, symbol in calls.items()}


def probe(name, pixel_size):
    import frida
    import winreg

    game = Path.cwd() / "bulanci.exe"
    expected = "2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39"
    if Path("native.sha256").exists():
        expected = Path("native.sha256").read_text()
    if hashlib.sha256(game.read_bytes()).hexdigest() != expected:
        raise ValueError("wrong game build")
    if not (game.parent / "wine/drive_c/windows").is_dir():
        raise ValueError("missing private Wine prefix")
    with winreg.CreateKey(winreg.HKEY_LOCAL_MACHINE, r"Software\SleepTeam\Bulanci") as key:
        winreg.SetValueEx(key, "Windowed", 0, winreg.REG_DWORD, 1)
    events = queue.Queue()
    pid = frida.spawn([str(game)], cwd=str(game.parent))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda reason, *_: events.put(({"type": reason}, None)))
        js = (HERE / f"{name}.js").read_text()
        if Path("sites.json").exists():
            js = (HERE / "image_probe.js").read_text() + "\n" + js
        script = session.create_script("const dllPath = " + json.dumps(str(game.with_name(f"{name}.dll"))) + ";\n" + js)
        script.on("message", lambda event, data: events.put((event, data)))
        script.load()
        frida.resume(pid)
        with Path("desktop.raw").open("wb") as screens:
            while True:
                event, frame = events.get(timeout=90)
                if event["type"] != "send" or not frame:
                    raise RuntimeError(event.get("stack", event))
                info = event["payload"]
                if not info.get("presented"):
                    break
                from dirty_rects import presented_frame
                screens.write(presented_frame(Path("Xvfb_screen0"), info, frame))
                script.post({"type": "captured"})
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


def run(script, unit, pixel_size, methods=None, prepare=None, *, sites=None, extra_files=(), validate=None):
    entry = Path(script).resolve()
    name = entry.stem
    if os.name == "nt" and sys.argv[1:] == ["--probe"]:
        probe(name, pixel_size)
        return
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf
    parser = argparse.ArgumentParser(description="Compare an isolated VC8 codec with both games.")
    options = parser.add_mutually_exclusive_group()
    options.add_argument("--native", type=Path, default=ROOT / "build/native/bulanci.exe")
    options.add_argument("--isolated", action="store_true", help="run the original PE and probe DLL only")
    parser.add_argument("--output", type=Path, default=ROOT / "build/verify")
    args = parser.parse_args()
    os.environ.setdefault("WINEDEBUG", "-all")
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    games = [("reference", leaf.reference_image(), None)]
    if sites is not None and not args.isolated:
        native = args.native.read_bytes()
        games.append(("native", native, linked_sites(native, args.native.with_suffix(".map"), sites)))
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        build(leaf, root, name, unit, methods or (), jobs=2)
        reference = root / "reference"
        for label, game, mapped in games:
            work = root / label
            work.mkdir()
            digest = hashlib.sha256(game).hexdigest()
            print(f"{label} SHA-256 {digest}", flush=True)
            (work / "bulanci.exe").write_bytes(game)
            if sites is not None:
                (work / "sites.json").write_text(json.dumps(mapped))
            if mapped:
                (work / "native.sha256").write_text(digest)
            shutil.copyfile(root / f"{name}.dll", work / f"{name}.dll")
            if prepare:
                prepare(game, work)
            # Keep each game's registry private. Complete DirectDraw commands on
            # the presenting thread before pausing it for the desktop capture.
            env = dict(os.environ, WINEPREFIX=str(work / "wine"), LIBGL_ALWAYS_SOFTWARE="1",
                       WINE_D3D_CONFIG="csmt=0")
            env.setdefault("LP_NUM_THREADS", "2")
            try:
                subprocess.run(["xvfb-run", "-a", "-s", "-screen 0 1280x1024x16 -nocursor -fbdir .",
                                "wine", runtime / "python.exe", "-B", leaf.winpath(entry), "--probe"],
                               cwd=work, check=True, env=env)
            finally:
                subprocess.run(["wineserver", "-w"], env=env, check=True, timeout=30)
            if validate:
                validate(work)
            if work != reference:
                for path in ("frame.json", "frame.raw", "desktop.raw", *extra_files):
                    if not filecmp.cmp(reference / path, work / path, shallow=False):
                        raise ValueError(f"{name} {path} differs between games")
        args.output.mkdir(parents=True, exist_ok=True)
        for path in ("frame.raw", "frame.json", "desktop.raw"):
            if (reference / path).stat().st_size:
                shutil.copyfile(reference / path, args.output / f"{name.removesuffix('_codec')}-{path}")
