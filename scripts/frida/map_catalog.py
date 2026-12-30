"""Verify EAP resource boundaries, level descriptions and the in-game list on both builds."""

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import struct
import sys

import display_loop
import gzip_stream
import player_colors

ROOT = display_loop.ROOT
sys.path.insert(0, str(ROOT / "tools/bulanci_unpack"))
import bulanci_unpack as pack

SITES = {"openPack": 0x401D80, "levelTable": 0x40A0B0, "addLevel": 0x40D360,
         "renderList": 0x406D00, "renderLevel": 0x40D490, "connect": display_loop.TRAINING_SITES["connect"]}


def scroll_levels():
    options = player_colors.selection(())
    scroll_delay_ms = 200
    options.update(interval=80, presentInterval=16)
    settle_frames = scroll_delay_ms // options["interval"] + 3
    positions = options["positions"]
    panel_top, list_top, list_bottom = 50, 270, 440
    track_x = 450
    positions.extend([[track_x, panel_top + list_top + 17]] * 4)
    options["clicks"].append([len(positions), 0x201])
    for y in range(panel_top + list_top + 15, panel_top + list_bottom + 1):
        positions.extend([[track_x, y]] * settle_frames)
    options["clicks"].append([len(positions), 0x202])
    positions.extend([[track_x + 10, panel_top + list_bottom]] * settle_frames)
    options["frames"] = len(positions) + 1
    return options


def describe(script):
    _, version, *text = gzip_stream.level_metadata(script, 1)
    split = text.index(0)
    if not text[split + 1:] or text[-1] or 0 in text[split + 1:-1]:
        raise ValueError("invalid level GUID string")

    def decode(units):
        return struct.pack(f"<{len(units)}H", *units).decode("utf-16-le")

    return dict(title=decode(text[:split]), version=version, guid=decode(text[split + 1:-1]))


def inspect(data, start=0):
    info, offsets = pack.container_directory(data, start)
    if start + info.container_total_bytes != len(data):
        raise ValueError("trailing bytes after GZIP directory")
    blocks, errors = [], {}
    for i in range(info.n_chunks):
        try:
            blocks.append(pack.decompress_chunk(data, info, offsets, i))
        except ValueError as exc:
            errors[i] = dict(block=i, error=str(exc), resources=[])
            blocks.append(None)

    def read(offset, size):
        if size < 0 or offset < 0 or offset + size > info.uncompressed_size:
            raise ValueError("read outside EAP payload")
        first, skip = divmod(offset, pack.CHUNK_SIZE)
        stop = (offset + size + pack.CHUNK_SIZE - 1) // pack.CHUNK_SIZE
        if any(i in errors for i in range(first, stop)):
            raise ValueError(f"unreadable level metadata at offset {offset}")
        return b"".join(blocks[first:stop])[skip:skip + size]

    count, = struct.unpack("<I", read(0, 4))
    headers, origin, tag = pack.parse_eap_bundle(read(0, 8 + count * pack.HEADER_RECORD_STRIDE))
    end = origin
    keys = set()
    for header in sorted(headers, key=lambda h: h.position):
        if header.id in keys or origin + header.position != end:
            raise ValueError(f"duplicate key or non-contiguous resource at {header.id:#x}")
        keys.add(header.id)
        if struct.unpack("<I", read(end, 4))[0] != header.class_id:
            raise ValueError(f"wrong class marker at {header.id:#x}")
        first = end // pack.CHUNK_SIZE
        end += 4 + header.size
        for i, error in errors.items():
            if first <= i <= (end - 1) // pack.CHUNK_SIZE:
                error["resources"].append(dict(key=header.id, classId=header.class_id))
    if end != info.uncompressed_size:
        raise ValueError("unaccounted resource data")
    levels = []
    sign = None
    for header in reversed(headers):
        offset = origin + header.position + 4
        if header.class_id == pack.CLASS_SIGN and sign is None:
            sign = pack.parse_sign(read(offset, header.size))
        elif header.class_id == pack.CLASS_SCRIPT:
            levels.append(dict(key=header.id, **describe(read(offset, header.size))))
    eligible = bool(start or (sign and sign["encoding"] == "utf-16-le" and sign["date"] >= "2006-01-16"))
    bitmaps = (pack.CLASS_BITMAP_JPEG, pack.CLASS_BITMAP_BMP, pack.CLASS_BITMAP_SPECIAL)
    return dict(sha256=hashlib.sha256(data).hexdigest(), bytes=len(data),
                decoded=sum(len(block) for block in blocks if block is not None),
                blocks=info.n_chunks, resources=len(headers), tag=tag, sign=sign,
                graphics=[h.id for h in headers if h.class_id in bitmaps],
                music=[h.id for h in headers if h.class_id == pack.CLASS_MP3],
                errors=list(errors.values()), eligible=eligible, levels=levels)


def map_files(directory):
    return sorted(p for p in directory.iterdir() if p.suffix.lower() == ".eap" and p.is_file())


def catalog(files):
    def scan(path):
        try:
            return path.name, inspect(path.read_bytes())
        except (ValueError, KeyError, IndexError, struct.error) as error:
            raise ValueError(f"{path.name}: {error}") from error

    with ThreadPoolExecutor(max_workers=4) as pool:
        return dict(pool.map(scan, files))


def verify_table(packs, table, added):
    opened = Counter((r["file"], r["accepted"]) for r in table["opened"])
    if opened != Counter((path, data["eligible"]) for path, data in packs.items()):
        raise ValueError("the game opened a different set of packs")
    levels = table["levels"]
    expected = [dict(file=name, **level) for name, data in packs.items() if data["eligible"]
                for level in data["levels"]]

    def identity(row):
        return row["file"], row["key"], row["version"], row["title"], row["guid"]

    if Counter(map(identity, levels)) != Counter(map(identity, expected)):
        raise ValueError("level table differs from the serialized script descriptions")
    if any(a["version"] > b["version"] for a, b in zip(levels, levels[1:])):
        raise ValueError("level versions out of order")
    last = {row["guid"]: i for i, row in enumerate(levels)}
    if added != [last[row["guid"]] for row in levels]:
        raise ValueError("lobby did not resolve each GUID to its last occurrence")
    return {row["file"]: levels[added[i]]["file"] for i, row in enumerate(levels) if i != added[i]}


def verify_lobby(work, packs):
    rows = display_loop.timeline(work)
    table, = (r for r in rows if r.get("event") == "catalog")
    lobby, = (r for r in rows if r.get("event") == "lobby")
    aliases = verify_table(packs, table, lobby["added"])
    painted = dict(lobby["painted"])
    expected = set(range(len(table["levels"])))
    if set(painted) != expected:
        raise ValueError(f"scroll coverage differs at rows {sorted(expected ^ painted.keys())}")
    viewport = lobby.get("viewport")
    left, right = (viewport[0], viewport[2]) if viewport else (263, 444)
    frame = None
    for i, bounds in sorted(painted.items(), key=lambda item: item[1]["frame"]):
        if viewport and not viewport[1] <= bounds["top"] < bounds["bottom"] <= viewport[3]:
            raise ValueError(f"row {i} is clipped by the lobby viewport")
        if bounds["frame"] != frame:
            frame = bounds["frame"]
            pixels = memoryview((work / f"menu-{frame:02}.raw").read_bytes()).cast("H")
        if not any((pixels[y * 800 + x] & 31) > (pixels[y * 800 + left] & 31)
                   for y in range(bounds["top"], bounds["bottom"]) for x in range(left + 5, right - 1)):
            raise ValueError(f"blank level title in row {i} on frame {frame}")
    return dict(rows=len(painted), uniqueLevels=len(set(lobby["added"])), aliases=aliases)


def replay(args, files, packs):
    import match_leaf as leaf
    image = leaf.reference_image()
    packs = {**packs, "bulanci.exe": inspect(image, pack.find_pe_overlay_start(image))}
    native = args.native.read_bytes()
    sites = display_loop.addresses(native, args.native.with_suffix(".map"), extra_sites=SITES)
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    display_loop.run_pair(native, sites, runtime, args.output, scroll_levels(),
                          Path(__file__).with_suffix(".js"), packs=files)
    lobby = verify_lobby(args.output / "reference", packs)
    if verify_lobby(args.output / "native", packs) != lobby:
        raise ValueError("lobby results disagree")
    return lobby


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--static", action="store_true", help="check the packs without running the game")
    args = display_loop.parse_build_args(parser, "map-catalog")
    files = map_files(args.directory)
    if not files:
        parser.error("no EAP files found")
    packs = catalog(files)
    args.output.mkdir(parents=True, exist_ok=True)
    errors = {name: data["errors"] for name, data in packs.items() if data["errors"]}
    totals = {key: sum(data[key] for data in packs.values())
              for key in ("bytes", "decoded", "resources", "blocks")}
    totals.update(files=len(files), intact=len(files) - len(errors), errors=errors)
    (args.output / "packs.json").write_text(json.dumps(packs, indent=2, ensure_ascii=False) + "\n")
    if not args.static:
        totals["lobby"] = replay(args, files, packs)
    summary = json.dumps(totals, indent=2, ensure_ascii=False)
    (args.output / "verification.json").write_text(summary + "\n")
    print(summary)
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
