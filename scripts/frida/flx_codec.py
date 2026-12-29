"""Replay master pack FLX streams under the original PE and rebuilt engine.

Run python scripts/frida/flx_codec.py. The independent stream, cached and
mid-playback handoff cases cover every stored frame and its loop boundary.
The RGB565 contact sheet and metadata are saved under build/verify.
"""

from pathlib import Path
import struct
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import image_probe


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


def prepare(original, work):
    sys.path.insert(0, str(image_probe.ROOT / "tools/bulanci_unpack"))
    import bulanci_unpack as pack

    raw, _ = pack.decompress_container(original, pack.find_pe_overlay_start(original))
    headers, start, _ = pack.parse_eap_bundle(raw)
    data = raw[start:]
    sheet_width = 1280
    records = bytearray()
    x = y = row_height = count = frames = 0
    for header in headers:
        if header.class_id != 52:
            continue
        blob = pack._slice_resource(header, data)
        size, largest, loop, _, width, height, _, _, _ = struct.unpack_from("<9I", blob)
        if size != len(blob) or not 0 < width <= sheet_width or not height:
            raise ValueError(f"invalid FLX header {header.id}")
        pos = 36
        offsets = set()
        while pos < size:
            offsets.add(pos - 36)
            length, = struct.unpack_from("<I", blob, pos)
            if not 5 <= length <= largest or pos + length > size:
                raise ValueError(f"invalid FLX frame at {pos} in {header.id}")
            pos += length
        if loop not in offsets:
            raise ValueError(f"invalid FLX loop in {header.id}")
        if x + width > sheet_width:
            x, y, row_height = 0, y + row_height + 3, 0
        records.extend(struct.pack("<5I", header.id, size, len(offsets), x, y))
        records.extend(blob)
        x += width + 3
        row_height = max(row_height, height)
        count += 1
        frames += len(offsets)
    if not count or not frames:
        raise ValueError("no FLX sprites in the reference image")
    meta = struct.pack("<4I", sheet_width, y + row_height, count, frames)
    (work / "sprites.bin").write_bytes(meta + records)
    (work / "edge.bin").write_bytes(edge_sprite())


if __name__ == "__main__":
    image_probe.run(__file__, "CDSFlxFile", 2, (0x47d7b0,), prepare)
