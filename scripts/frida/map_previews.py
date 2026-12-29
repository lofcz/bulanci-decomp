"""Compare the loading screen and first arena frame of each editor map in offline training."""

import argparse
import json
import os
from pathlib import Path
import sys

import display_loop
import map_catalog

ROOT = display_loop.ROOT
SITES = {
    "play": 0x401BE0, "startGame": 0x413CE0, "endModal": 0x42C3C0, "endRound": 0x413180,
    "setSound": 0x41BA60, "getResource": 0x413B20, "assign": 0x42D510, "constructCounter": 0x410E20,
    "showArena": 0x41C140, "destroyArena": 0x41B850, "loadMusic": 0x41D2E0,
    "lookup": 0x413560, "openPack": map_catalog.SITES["openPack"], "handleError": 0x401A70,
}


def batches(packs, limit):
    if limit < 1:
        raise ValueError("batch size must be positive")
    group, seen = [], set()
    for name, pack in packs.items():
        if (not pack["eligible"] or pack["tag"] != map_catalog.pack.FORMAT_TAG_EDITOR
                or len(pack["levels"]) != 1 or not pack["graphics"] or len(pack["music"]) > 1):
            raise ValueError(f"{name} is not a single editor level")
        level, = pack["levels"]
        if not level["guid"]:
            raise ValueError(f"{name} has no level GUID")
        if len(group) == limit or level["guid"] in seen:
            yield group
            group, seen = [], set()
        seen.add(level["guid"])
        group.append(dict(file=name, **level, graphics=pack["graphics"], music=next(iter(pack["music"]), 0)))
    if group:
        yield group


def verify_previews(rows, levels):
    events = [row for row in rows if row.get("event") in ("select", "world", "end") or "sha256" in row]
    if len(events) != 5 * len(levels):
        raise ValueError("incomplete preview sequence")
    for i, level in enumerate(levels):
        selection, world, loading, arena, end = events[5 * i:5 * i + 5]
        name = level["file"]
        if (selection.get("file") != name or world.get("event") != "world" or end.get("event") != "end"
                or loading.get("sha256") == arena.get("sha256")):
            raise ValueError(f"{name} missing round or static frames")
        expected = {level["key"], *level["graphics"]}
        for scene, frame in (("loading", loading), ("arena", arena)):
            stats = frame["gameplay"]
            if (stats["scene"] != scene or stats["source"] != name or stats["file"] != name
                    or stats["key"] != level["key"] or stats["music"] != level["music"]
                    or set(stats["resources"]) != expected):
                raise ValueError(f"{name} incorrect provider or resources during {scene}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--native", type=Path, default=ROOT / "build/native/bulanci.exe")
    parser.add_argument("--output", type=Path, default=ROOT / "build/verify/map-previews")
    parser.add_argument("--batch-size", type=int, default=128)
    args = parser.parse_args()
    files = map_catalog.map_files(args.directory)
    if not files:
        parser.error("no EAP files found")
    sys.path.insert(0, str(ROOT / "scripts"))
    native = args.native.read_bytes()
    sites = display_loop.addresses(native, args.native.with_suffix(".map"), True, SITES)
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    packs = map_catalog.catalog(files)
    results = {}
    for number, levels in enumerate(batches(packs, args.batch_size), 1):
        output = args.output / f"batch{number}"
        print(f"Batch {number}, {len(levels)} levels", flush=True)
        options = dict(training=True, previews=levels, interval=16, frames=2 * len(levels))
        paths = [args.directory / level["file"] for level in levels]
        display_loop.run_pair(native, sites, runtime, output, options, Path(__file__).with_suffix(".js"),
                              packs=paths)
        for frame in display_loop.timeline(output / "reference"):
            if "sha256" not in frame:
                continue
            stats = frame["gameplay"]
            name, scene = stats["file"], stats["scene"]
            entry = results.setdefault(name, dict(sha256=packs[name]["sha256"], batch=output.name))
            entry[scene] = dict(frame=display_loop.frame_name(frame), sha256=frame["sha256"])
    if results.keys() != packs.keys():
        raise ValueError("incomplete map coverage")
    (args.output / "previews.json").write_text(json.dumps(results, indent=2, ensure_ascii=False) + "\n")
    print(f"{len(results)} maps and {2 * len(results)} frames verified with level music disabled.")


if __name__ == "__main__":
    main()
