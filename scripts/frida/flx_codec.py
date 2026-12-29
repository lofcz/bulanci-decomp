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


if __name__ == "__main__":
    image_probe.run(__file__, "CDSFlxFile", 2, (0x47d7b0,), prepare)
