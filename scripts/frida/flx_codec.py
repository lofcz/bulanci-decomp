"""Replay master pack FLX streams under the original PE and rebuilt engine.

Run python scripts/frida/flx_codec.py after build_game.py, or use --isolated
for the original PE and DLL alone. Stream, cache and mid-playback handoff
cover every stored frame and loop boundary. The RGB565 contact sheet,
desktop pages and metadata are saved under build/verify.
"""

import json
from pathlib import Path
import struct
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import image_probe


SITES = {
    0x431b70: "?DecompressToImage@CDSJpegImage@@SAXPAVIDSStream@@HPAVIDSImage@@@Z",
    0x432740: "?DecodeRleColor@CDSFlxFile@@SAXIPBEPAX@Z",
    0x432780: "?DecodeDeltaColor@CDSFlxFile@@SAXIPBEPAX@Z",
    0x432800: "?DecodePaletteBgr@CDSFlxFile@@SAXIPBEPAX@Z",
    0x4370b0: None, 0x430c50: None, 0x430d60: None, 0x432a50: None,
    0x407e20: None, 0x4368d0: None, 0x437290: None, 0x42e9f0: None, 0x436f40: None,
}


def edge_sprite():
    """Exercise raw-copy chunks and run lengths outside the master pack."""
    def frame(*chunks):
        body = b"".join(struct.pack("<IB", 5 + len(data), kind) + data for kind, data in chunks)
        return struct.pack("<IB", 5 + len(body), len(chunks)) + body

    width = height = 257
    pattern = bytes(range(256))
    pixels = pattern * 258 + b"\x80"
    assert len(pixels) == width * height
    palette = bytes((0, 255)) + pattern * 3
    # 65,536 repeats followed by 513 repeats.
    mask = struct.pack("<BHB BHB", 0, 65535, 223, 0, 512, 97)
    # Longest short literal and repeat, then a long run crossing 64 KiB.
    runs = bytes((128,)) + pattern[:128] + bytes((127, 61))
    runs += struct.pack("<BHB BHB", 0, 65535, 117, 0, 256, 91)
    # Extended skip followed by a long literal, a long repeat and one byte.
    delta = struct.pack("<BHBh", 255, 65535, 128, -257) + pattern + b"\xff"
    delta += struct.pack("<BBhB BBhB", 0, 128, 255, 15, 0, 128, 0, 25)
    # A skip-only packet, the longest extended literal and repeat, then a
    # normal literal. The unmodified trailing mask bytes must be preserved.
    delta_mask = struct.pack("<BB BBh", 2, 0, 1, 128, -32768) + pattern * 128
    delta_mask += struct.pack("<BBhB Bb", 1, 128, 32767, 241, 0, -127) + pattern[:127]
    regions = b"".join(struct.pack("<Bhh", i, -i, i * 7) for i in range(33))
    frames = [
        frame((9, palette), (8, pixels), (14, mask)),
        frame((0, runs), (11, regions), (12, struct.pack("<H", 65535))),
        frame((4, delta), (15, delta_mask), (10, struct.pack("<hh", -32768, 32767))),
        frame((1, b""), (16, b""), (255, b""), (13, b"\x7f")),
    ]
    body = b"".join(frames)
    return struct.pack("<9I", 36 + len(body), max(map(len, frames)), len(frames[0]),
                       0xffffffff, width, height, 3, 250, len(frames) - 1) + body


def scan(blob, label, calls):
    """Count decoder dispatches directly from the file's chunk directory."""
    size, largest, loop = struct.unpack_from("<3I", blob)
    offsets = set()
    pos = 36
    while pos < size:
        offsets.add(pos - 36)
        length, count = struct.unpack_from("<IB", blob, pos)
        if not 5 <= length <= largest or pos + length > size:
            raise ValueError(f"invalid FLX frame at {pos} in {label}")
        # All three modes decode the complete sequence, loop and restart.
        runs = 3 * (1 + (pos == 36 + loop) + (pos == 36))
        chunk = pos + 5
        for _ in range(count):
            span, kind = struct.unpack_from("<IB", blob, chunk)
            if span < 5 or chunk + span > pos + length:
                raise ValueError(f"invalid FLX chunk at {chunk} in {label}")
            if kind in (0, 14):
                calls[0] += runs
            elif kind in (4, 15):
                calls[1] += runs
            elif kind == 9:
                calls[2] += runs
            chunk += span
        pos += length
    if loop not in offsets:
        raise ValueError(f"invalid FLX loop in {label}")
    return len(offsets)


def prepare(original, work):
    sys.path.insert(0, str(image_probe.ROOT / "tools/bulanci_unpack"))
    import bulanci_unpack as pack

    raw, _ = pack.decompress_container(original, pack.find_pe_overlay_start(original))
    headers, start, _ = pack.parse_eap_bundle(raw)
    data = raw[start:]
    sheet_width = 1280
    records = bytearray()
    x = y = row_height = count = frames = 0
    calls = [0, 0, 0]
    for header in headers:
        if header.class_id != 52:
            continue
        blob = pack._slice_resource(header, data)
        size, width, height = struct.unpack_from("<I12xII", blob)
        if size != len(blob) or not 0 < width <= sheet_width or not height:
            raise ValueError(f"invalid FLX header {header.id}")
        total = scan(blob, header.id, calls)
        if x + width > sheet_width:
            x, y, row_height = 0, y + row_height + 3, 0
        records.extend(struct.pack("<5I", header.id, size, total, x, y))
        records.extend(blob)
        x += width + 3
        row_height = max(row_height, height)
        count += 1
        frames += total
    if not count or not frames:
        raise ValueError("no FLX sprites in the reference image")
    meta = struct.pack("<4I", sheet_width, y + row_height, count, frames)
    (work / "sprites.bin").write_bytes(meta + records)
    edge = edge_sprite()
    edge_calls = [0, 0, 0]
    scan(edge, "boundary", edge_calls)
    (work / "edge.bin").write_bytes(edge)
    (work / "expected.json").write_text(json.dumps(dict(calls=calls, edgeCalls=edge_calls)))


def validate(work):
    info = json.loads((work / "frame.json").read_text())
    for key, expected in json.loads((work / "expected.json").read_text()).items():
        if info[key] != expected:
            raise ValueError(f"RLE, delta, palette {key} {info[key]} differ from {expected}")
    edge = struct.unpack_from("<II", (work / "edge.bin").read_bytes(), 16)
    pages = 0
    with (work / "desktop.raw").open("rb") as display:
        for path, w, h in (("frame.raw", info["width"], info["height"]), ("edge.raw", *edge)):
            pixels = (work / path).read_bytes()
            if len(pixels) != w * h * 2:
                raise ValueError(f"{path} has invalid dimensions")
            for top in range(0, h, 600):
                for left in range(0, w, 800):
                    page = bytearray(b"\x31" * 960000)
                    span = 2 * min(w - left, 800)
                    for y in range(min(h - top, 600)):
                        offset = ((top + y) * w + left) * 2
                        page[y * 1600:y * 1600 + span] = pixels[offset:offset + span]
                    if display.read(960000) != page:
                        raise ValueError(f"{path} displayed page differs at {left}, {top}")
                    pages += 1
        if display.read(1):
            raise ValueError("unexpected extra FLX desktop frame")
    print(f"{info['decoded']:,} pack and {info['edgeDecoded']} boundary frames, "
          f"{pages} desktop pages and {(work / 'playback.bin').stat().st_size:,} playback bytes.",
          flush=True)


if __name__ == "__main__":
    image_probe.run(__file__, "CDSFlxFile", 2, (0x47d7b0,), prepare, sites=SITES,
                    extra_files=("sprites.bin", "edge.bin", "edge.raw", "playback.bin"), validate=validate)
