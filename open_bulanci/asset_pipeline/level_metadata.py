from __future__ import annotations

import argparse
import json
import re
import struct
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


def animation(raw: bytes) -> dict:
    size, _, resume, _, width, height, _, duration, count = struct.unpack_from("<9I", raw)
    if size != len(raw) or count == 0:
        raise ValueError("Invalid FLX video header")
    frames, moves, markers = [], [], []
    cursor = 36
    while cursor < size:
        frame = len(frames)
        frames.append(cursor - 36)
        length, chunks = struct.unpack_from("<IB", raw, cursor)
        end = cursor + length
        cursor += 5
        for _ in range(chunks):
            length, opcode = struct.unpack_from("<IB", raw, cursor)
            if opcode == 10:
                dx, dy = struct.unpack_from("<hh", raw, cursor + 5)
                moves.append([frame, dx, dy])
            elif opcode == 12:
                marker, = struct.unpack_from("<H", raw, cursor + 5)
                markers.append([frame, marker])
            cursor += length
        if cursor != end:
            raise ValueError("Invalid FLX frame boundary")
    if len(frames) != count + 1 or frames[1] != resume:
        raise ValueError("Expected one ring frame followed by frame 1")
    result = dict(width=width, height=height, duration_ms=duration, frames=count)
    if moves:
        result["moves"] = moves
    if markers:
        result["markers"] = markers
    return result


def jpeg_dimensions(raw: bytes) -> tuple[int, int]:
    if not raw.startswith(b"\xff\xd8"):
        raise ValueError("Invalid JPEG header")
    cursor = 2
    while cursor < len(raw):
        marker, length = struct.unpack_from(">HH", raw, cursor)
        if marker in (0xFFC0, 0xFFC1, 0xFFC2):
            height, width = struct.unpack_from(">HH", raw, cursor + 5)
            return width, height
        if length < 2:
            break
        cursor += length + 2
    raise ValueError("JPEG has no start of frame")


def collect(directory: Path) -> dict:
    used = set()
    for path in (ROOT / "paks/base_levels/levels").glob("*.luau"):
        used.update(map(int, re.findall(r"\b\d{5,}\b", path.read_text(encoding="utf-8"))))
    resources = {}
    for path in sorted(directory.glob("res_*.bin")):
        _, key, kind, _ = path.name.split("_", 3)
        key = int(key)
        if key not in used:
            continue
        if kind == "52":
            resources[key] = animation(path.read_bytes())
        elif kind in ("21", "28"):
            raw = path.read_bytes()
            width, height = jpeg_dimensions(raw) if kind == "21" else struct.unpack_from("<II", raw)
            resources[key] = dict(width=width, height=height)
    if not resources:
        raise ValueError("No matching image or animation resources")
    return resources


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("directory", type=Path, nargs="?", default=ROOT.parent / "unpacked/overlay")
    parser.add_argument("-o", type=Path, default=ROOT / "core/src/levels/stock.json")
    args = parser.parse_args()
    entries = []
    for key, asset in collect(args.directory).items():
        fields = []
        for field, value in asset.items():
            if field == "moves":
                moves = [json.dumps(move) for move in value]
                rows = [", ".join(moves[i:i+6]) for i in range(0, len(moves), 6)]
                text = "[\n      " + ",\n      ".join(rows) + "\n    ]"
            else:
                text = json.dumps(value)
            fields.append(f'"{field}": {text}')
        entries.append(f'  "{key}": {{' + ", ".join(fields) + "}")
    args.o.write_text("{\n" + ",\n".join(entries) + "\n}\n", encoding="utf-8")


if __name__ == "__main__":
    main()
