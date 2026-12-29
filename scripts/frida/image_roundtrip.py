"""Replay all embedded CDSImage and CDSFont resources in both game executables.

Run python scripts/frida/image_roundtrip.py after python scripts/build_game.py.
The metadata and concatenated RGB565 surfaces go under build/verify/images.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import queue
import re
import shutil
import struct
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SITES = {
    "cast": 0x42e9f0, "stream": 0x430c50, "init": 0x430d60, "buffer": 0x430a70,
    "image": 0x437290, "font": 0x437560, "allocate": 0x436f40, "blit": 0x4368d0,
    "layout": 0x4375e0, "render": 0x42bc00, "teamColors": 0x413c50,
}


def addresses(image, linker_map):
    table = linker_map.read_text(encoding="latin1")
    header, = struct.unpack_from("<I", image, 60)
    timestamp, = struct.unpack_from("<I", image, header + 8)
    stamp = re.search(r"Timestamp is ([0-9a-fA-F]+)", table)
    if not stamp or int(stamp[1], 16) != timestamp:
        raise ValueError("the linker map and executable have different timestamps")
    manifest = ROOT / "config/bulanci/matches.jsonl"
    symbols = {int(row["va"], 16): row["symbol"] for row in map(json.loads, manifest.read_text().splitlines())}
    sites = {symbols[va]: key for key, va in SITES.items()}
    result = {}
    for line in table.splitlines():
        fields = line.split()
        if len(fields) >= 4 and fields[1] in sites:
            result[sites[fields[1]]] = int(fields[2], 16)
    if result.keys() != SITES.keys():
        raise ValueError(f"unresolved methods {SITES.keys() - result.keys()}")
    return result


def extract(image):
    import bulanci_unpack as pack

    raw, _ = pack.decompress_container(image, pack.find_pe_overlay_start(image))
    headers, start, _ = pack.parse_eap_bundle(raw)
    data = raw[start:]
    records = bytearray()
    ids = []
    for header in headers:
        if header.class_id not in (pack.CLASS_BITMAP_SPECIAL, pack.CLASS_FONT):
            continue
        blob = pack._slice_resource(header, data)
        records.extend(struct.pack("<III", header.id, header.class_id, len(blob)))
        records.extend(blob)
        ids.append(header.id)
    if not ids:
        raise ValueError("no image resources")
    return records, ids


def probe(work):
    import frida

    config = json.loads((work / "options.json").read_text())
    game = work / "bulanci.exe"
    if hashlib.sha256(game.read_bytes()).hexdigest() != config["sha256"]:
        raise ValueError("unexpected game executable")
    events = queue.Queue()
    pid = frida.spawn([str(game)], cwd=str(work))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda reason, *_: events.put({"type": reason}))
        source = (HERE / "image_roundtrip.js").read_text()
        script = session.create_script(f"const sites = {json.dumps(config['sites'])};\n" + source)
        script.on("message", lambda event, _: events.put(event))
        script.load()
        frida.resume(pid)
        event = events.get(timeout=90)
        if event["type"] != "send":
            raise RuntimeError(event.get("stack", event))
        (work / "results.json").write_text(json.dumps(event["payload"], indent=2))
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def compare(output, ids):
    original, built = output / "reference", output / "native"
    rows = json.loads((original / "results.json").read_text())
    if rows != json.loads((built / "results.json").read_text()) or [x["id"] for x in rows] != ids:
        raise ValueError("resource metadata or text bounds differ")
    with (original / "renders.raw").open("rb") as a, (built / "renders.raw").open("rb") as b:
        for row in rows:
            size = row["rows"] * row["pitch"]
            expected, actual = a.read(size), b.read(size)
            if len(expected) != size or len(actual) != size:
                raise ValueError(f"truncated output for {row['id']}")
            if expected != actual:
                offset = next(i for i, pair in enumerate(zip(expected, actual)) if pair[0] != pair[1])
                y, x = divmod(offset, row["pitch"])
                raise ValueError(f"resource {row['id']} differs at ({x // 2}, {y})")
            span = (row["height"] + 4) * row["pitch"]
            pictures = {actual[i * span:(i + 1) * span] for i in range(row["variants"])}
            if len(pictures) != row["variants"] or any(not picture.strip(b"\x31") for picture in pictures):
                raise ValueError(f"missing image or team palette variation in {row['id']}")
            if row["isFont"]:
                text = actual[(row["height"] + 4) * row["pitch"]:]
                if not text.strip(b"\x31"):
                    raise ValueError(f"font {row['id']} produced no text")
        if a.read(1) or b.read(1):
            raise ValueError("extra rendered bytes")
    fonts = sum(row["isFont"] for row in rows)
    masks = sum(row["mask"] for row in rows)
    print(f"{len(rows) - fonts} images, {masks} masks and {fonts} fonts round-tripped "
          f"{sum(x['size'] for x in rows):,} bytes. "
          f"All {sum(x['variants'] for x in rows)} RGB565 renders agree.")


def main():
    if os.name == "nt" and sys.argv[1:] == ["--probe"]:
        probe(Path.cwd())
        return
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, default=ROOT / "build/native/bulanci.exe")
    parser.add_argument("--output", type=Path, default=ROOT / "build/verify/images")
    args = parser.parse_args()
    sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "tools/bulanci_unpack")]
    import match_leaf as leaf

    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    env = dict(os.environ, WINEPREFIX=str(runtime / "wine"), WINEDEBUG="-all", LIBGL_ALWAYS_SOFTWARE="1")
    native = args.native.read_bytes()
    reference = leaf.reference_image()
    mapped = addresses(native, args.native.with_suffix(".map"))
    records, ids = extract(reference)
    if extract(native)[0] != records:
        raise ValueError("the embedded image resources differ between executables")
    for label, game, sites in (("reference", reference, SITES), ("native", native, mapped)):
        print(f"Starting {label}", flush=True)
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            options = {"sites": sites, "sha256": hashlib.sha256(game).hexdigest()}
            (work / "bulanci.exe").write_bytes(game)
            (work / "options.json").write_text(json.dumps(options))
            (work / "resources.bin").write_bytes(records)
            subprocess.run(["flock", "-o", str(runtime / "trace.lock"), "xvfb-run", "-a", "-s",
                            "-screen 0 1024x768x16", "wine", str(runtime / "python.exe"), "-B",
                            leaf.winpath(Path(__file__)), "--probe"], cwd=work, check=True, env=env)
            destination = args.output / label
            destination.mkdir(parents=True, exist_ok=True)
            for name in ("results.json", "options.json", "renders.raw"):
                shutil.copyfile(work / name, destination / name)
    compare(args.output, ids)


if __name__ == "__main__":
    main()
