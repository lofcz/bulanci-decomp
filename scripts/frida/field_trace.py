"""Trace selected fields in a local training game under Wine and Xvfb.

Run python scripts/frida/field_trace.py after the exact build. Set
BULANCI_RELEASE=1.82 to trace that build instead of 1.80. Requires the
display_loop Frida runtime and hardware breakpoints for owned tasks on
x86-64 Linux. Each nextPC is the instruction pointer after a sampled access
on the game's main thread. A zero count applies only to the recorded lifetime.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile

SCRIPT = Path(__file__).resolve()
sys.path.insert(0, str(SCRIPT.parent))
import display_loop
import gzip_stream

ROOT = display_loop.ROOT
CASES = {
    "registry": {"CDSClassRegistry": ("IDSImage.id", "IDSAudioSource.id")},
    "app": {"CDSApp": ("mouseIndex",)},
    "menu": {"CAdvertising": ("dismissBlocked",), "CExitDlg": ("centrumLogo",)},
    "actor": {"CListViewer": ("items.size",), "CBulanek": ("previousWeaponAnchor.x",)},
    "arena": {"CStartGame2": ("levelList",), "CGaming": ("insertLayer",)},
    "array": {"CGaming.reservedItems": ("capacity", "size")},
    "layout": {"CGaming": ("insertLayer",)},
    "settings": {"CBulanciConfigStore": ("historyPage.low",)},
}
MARKER = 0x13579BDF
SITES = {
    "classRegistry": 0x42E8F0, "tryCast": 0x42E9A0, "palette": 0x413C50,
    "winMain": 0x402680, "gameCtor": 0x4026F0, "advertising": 0x40E5F0,
    "advertisingDtor": 0x401A10, "exitDialog": 0x411B50, "windowDtor": 0x401910,
    "listViewer": 0x408C00, "listViewerDtor": 0x408020, "actorCtor": 0x41E4B0,
    "actorDtor": 0x41ADB0, "lobby": 0x4104F0, "lobbyDtor": 0x40BB90,
    "arenaDtor": 0x41B850, "defaults": 0x40A290, "readPastEnd": 0x435265,
    "narrowReturn": 0x42E37B, "saveSetting": 0x409E14, "writeResult": 0x438086,
}


def probe():
    import winreg

    work = Path.cwd()
    if not (work / "wine/drive_c/windows").samefile(Path(os.environ["SystemRoot"])):
        raise ValueError("expected the private game prefix")
    registry = r"Software\SleepTeam\Bulanci"
    seed = work / "seed"
    if seed.exists():
        with winreg.CreateKey(winreg.HKEY_LOCAL_MACHINE, registry) as key:
            winreg.SetValueEx(key, "Config", 0, winreg.REG_BINARY, seed.read_bytes())
    if (work / "previous").exists():
        with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, registry) as key:
            data, kind = winreg.QueryValueEx(key, "Config")
            if kind != winreg.REG_BINARY or data != (work / "previous").read_bytes():
                raise ValueError("the prior game save is missing or changed")
    display_loop.run_process(work)
    if json.loads((work / "options.json").read_text())["fields"] != "settings":
        return
    with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, registry) as key:
        data, kind = winreg.QueryValueEx(key, "Config")
        if kind != winreg.REG_BINARY:
            raise ValueError("unexpected Config value type")
        (work / "saved").write_bytes(data)


def profile(blob, marker=None, *, clear_names=True):
    raw = b"".join(gzip_stream.decode(blob)[0])
    if len(raw) < 2 or raw[0] != 180:
        raise ValueError("expected config version 180")
    pos = 2 + raw[1] * 6
    result = bytearray(raw[:pos])
    for _ in range(6):
        if pos + 6 > len(raw):
            raise ValueError("truncated player binding")
        length, = struct.unpack_from("<I", raw, pos + 2)
        end = pos + 6 + 2 * length
        if end > len(raw):
            raise ValueError("truncated player name")
        if marker is not None and clear_names:
            result.extend(raw[pos:pos + 2] + bytes(4))
        else:
            result.extend(raw[pos:end])
        pos = end
    rest = raw[pos:]
    skip = struct.calcsize("<4B2B3Ii")
    if len(rest) < skip + 16:
        raise ValueError("truncated round settings")
    guid_length, = struct.unpack_from("<I", rest, skip + 8)
    if skip + 16 + guid_length > len(rest):
        raise ValueError("truncated level GUID or score count")
    offset = len(result) + skip
    data = result + rest
    if marker is not None:
        struct.pack_into("<i", data, offset, marker)
    return data, offset


def validate(case, watches, trace, expected_frames, training):
    if [r["name"] for r in watches] != list(CASES[case]):
        raise ValueError(f"{case}: incomplete object lifetimes")
    for record in watches:
        if record["end"] <= record["begin"]:
            raise ValueError(f"{record['name']}: no frame bodies observed")
        for field in CASES[case][record["name"]]:
            sample = record["fields"][field]
            if len(sample["nextPC"]) < 2:
                raise ValueError(f"{record['name']}: missing independent accesses to {field}")
    finished, = (r for r in trace if r.get("event") == "finished")
    if finished["result"] or not finished["released"]:
        raise ValueError(f"unclean shutdown: {finished}")
    state, = (r for r in trace if r.get("event") == "fields")
    if 11 not in state["descriptors"] or not state["casts"].get("13"):
        raise ValueError("missing registration or image casts")
    frames = [r for r in trace if "sha256" in r]
    if len(frames) < 2 or len({r["sha256"] for r in frames}) < 2:
        raise ValueError("missing or static displayed frames")
    if len(frames) != expected_frames:
        raise ValueError(f"{case}: captured {len(frames)} of {expected_frames} frames")
    if case == "menu":
        exits = [r["frame"] for r in trace if r.get("event") == "menuExit"]
        if exits != [expected_frames]:
            raise ValueError(f"expected to close the menu after frame {expected_frames}, got {exits}")
        state = dict(state, exitFrame=exits[0])
    if training:
        if not all("gameplay" in frame for frame in frames):
            raise ValueError("missing gameplay frames")
        play = frames[-1]["gameplay"]
        if not (play["pressed"] and play["released"] and play["player"] and play["bullet"]):
            raise ValueError("missing input or projectile coverage")
        if len({tuple(r["gameplay"]["bounds"]) for r in frames}) < 2:
            raise ValueError("local actor did not move")
    return dict(state, watches=watches, frames=[r["sha256"] for r in frames])


def sites():
    import release

    rows = (ROOT / "config/bulanci/matches.jsonl").read_text().splitlines()
    addresses = {k: v for row in map(json.loads, rows) for k, v in row["bindings"].items()}
    data = {k: addresses[v] for k, v in display_loop.DATA.items()}
    locations = display_loop.SITES | data | display_loop.TRAINING_SITES | SITES
    return {name: release.address(va) for name, va in locations.items()}


def run(work, output, case, label, image, training, seed=None):
    import match_leaf as leaf
    import field_watch

    print(f"Watching {label}", flush=True)
    previous = work / "previous"
    previous.unlink(missing_ok=True)
    if seed is None and (work / "saved").exists():
        (work / "saved").rename(previous)
    for path in [*work.glob("watch-*.json"), *work.glob("armed-*"), work / "seed",
                 work / "saved", work / "trace.json"]:
        path.unlink(missing_ok=True)
    if seed is not None:
        (work / "seed").write_bytes(seed)
    options = dict(training=training, frames=144 if training else 56, interval=16, sites=sites(),
                   fields=case, sha256=hashlib.sha256(image).hexdigest(),
                   positions=[[210 + i * 4, 25 + i * 5] for i in range(55)])
    (work / "bulanci.exe").write_bytes(image)
    (work / "options.json").write_text(json.dumps(options))
    shutil.copyfile(SCRIPT.with_suffix(".js"), work / "probe.js")
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    env = dict(os.environ, WINEPREFIX=str(work / "wine"), WINEDEBUG="-all",
               LIBGL_ALWAYS_SOFTWARE="1", WINE_D3D_CONFIG="csmt=0")
    env.setdefault("LP_NUM_THREADS", "2")
    command = ["xvfb-run", "-a", "-n", str(300 + os.getpid() % 4000), "-s",
               "-screen 0 1280x1024x16 -nocursor -fbdir .",
               "wine", str(runtime / "python.exe"), "-B", leaf.winpath(SCRIPT), "--probe"]
    try:
        with subprocess.Popen(command, cwd=work, env=env) as proc:
            try:
                watches = field_watch.observe(proc, work)
            except BaseException:
                if proc.poll() is None:
                    subprocess.run(["wineserver", "-k"], env=env, timeout=10)
                raise
    finally:
        subprocess.run(["wineserver", "-w"], env=env, check=True, timeout=30)
    trace = json.loads((work / "trace.json").read_text())
    result = validate(case, watches, trace, options["frames"], training)
    result["sha256"] = options["sha256"]
    result["training"] = training
    for row in watches:
        fields = ", ".join(f"{key}={value['count']}" for key, value in row["fields"].items())
        print(f"  {row['name']} {fields}", flush=True)
    for name in (1, len(result["frames"])):
        file = display_loop.frame_name({"frame": name, **({"gameplay": True} if training else {})})
        shutil.copyfile(work / file, output / f"{label}-{name}.raw")
    return result, (work / "saved").read_bytes() if case == "settings" else None


def settings(work, output, reference, exact):
    import release

    results = {}

    def replay(name, image, training=False, seed=None):
        state, blob = run(work, output, "settings", name, image, training, seed)
        if hashlib.sha256(blob).hexdigest() != state.get("written"):
            raise ValueError(f"{name}: registry value does not match the successful game write")
        raw, offset = profile(blob)
        if offset != state["savedOffset"]:
            raise ValueError(f"{name}: binding lengths disagree with the live stream position")
        state["value"], = struct.unpack_from("<i", raw, offset)
        results[name] = state
        return blob

    defaults = replay("factory", reference)
    reloaded = replay("reload", exact)
    narrow_names = release.NAME == "1.80"
    if defaults != reloaded or results["factory"]["defaults"] != 1:
        raise ValueError("factory settings changed on reload")
    failure = results["reload"].get("failedName")
    if narrow_names:
        if results["reload"]["defaults"] != 1 or not failure or failure["requested"] <= failure["available"]:
            raise ValueError("missing the narrow name read failure on reload")
        print(f"  Name read failed at {failure['offset']} with {failure['requested']} bytes "
              f"requested and {failure['available']} remaining")
    elif results["reload"]["defaults"] or failure:
        raise ValueError("wide player names failed to reload")
    saved = []
    for name, image, value in (("control", reference, 0), ("marker", exact, MARKER)):
        raw, _ = profile(defaults, value, clear_names=narrow_names)
        first = replay(name, image, True, gzip_stream.encode(raw))
        after = replay(name + "-restart", image, True)
        for key in (name, name + "-restart"):
            if results[key]["defaults"] or results[key]["value"] != value:
                raise ValueError(f"{key}: setting did not round-trip")
        saved.append([profile(blob) for blob in (first, after)])
    for (a, i), (b, j) in zip(*saved):
        if i != j or a[:i] != b[:j] or a[i + 4:] != b[j + 4:]:
            raise ValueError("other settings changed between control and marker")
    for suffix in ("", "-restart"):
        if results["control" + suffix]["frames"] != results["marker" + suffix]["frames"]:
            raise ValueError(f"displayed frames differ for the marked profile{suffix}")
    print("  The setting survived restart and both frame sequences match")
    return results


def main():
    if os.name == "nt" and sys.argv[1:] == ["--probe"]:
        probe()
        return
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--case", dest="cases", action="append", choices=CASES,
                        help="repeat to select cases, defaults to all")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf
    import release
    if args.output is None:
        args.output = ROOT / "build/verify" / ("fields" + release.SUFFIX)
    reference = leaf.reference_image()
    exact = (ROOT / ("build/exact" + release.SUFFIX) / "bulanci.exe").read_bytes()
    if reference != exact:
        raise ValueError(f"rebuild with scripts/build_game.py --exact --release {release.NAME} before tracing")
    args.output.mkdir(parents=True, exist_ok=True)
    for case in dict.fromkeys(args.cases or CASES):
        with tempfile.TemporaryDirectory(prefix="bulanci-fields-") as directory:
            work = Path(directory)
            if case == "settings":
                result = settings(work, args.output, reference, exact)
            else:
                result, _ = run(work, args.output, case, case, exact, case != "menu")
            (args.output / f"{case}.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
