"""Verify the engine JPEG streams, rebuilt IJG codec and image conversion.

Run python scripts/frida/jpeg_codec.py on the Wine host after build_game.py,
or pass --isolated for the reference PE and probe DLL only. Compare the first
embedded JPEG, 770 conversion cases and two restart-marker streams.
"""

import json
from pathlib import Path
import struct
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import image_probe

SITES = dict.fromkeys((
    0x431670, 0x436d50, 0x4368d0, 0x437290, 0x42e9f0, 0x436f40,
    0x431590, 0x431510,
    0x45ecc0, 0x45f6e0, 0x45f230, 0x45eee0, 0x45ef60, 0x45edf0,
    0x45d1a0, 0x45e6a0, 0x45d160, 0x45ec10, 0x45e790,
))
# Map the two RGB/BGR scanline loops independently of their byte-match status.
SITES[0x431b70] = "?DecompressToImage@CDSJpegImage@@SAXPAVIDSStream@@HPAVIDSImage@@@Z"
SITES[0x431e50] = "?CompressFromImage@CDSJpegImage@@SAXPAVIDSStream@@PAVIDSImage@@H@Z"


def cases(width, height):
    yield width, height, 5, (3 * width + 3) & ~3, 75
    for w, h in ((1, 1), (1, 17), (17, 1), (8, 8), (15, 16), (16, 15),
                 (16, 16), (17, 17), (31, 32), (32, 31), (89, 61)):
        for fmt, bits in enumerate((1, 2, 4, 8, 16, 24, 32)):
            row = (w * bits + 7) // 8
            for stride in ((row + 3) & ~3, row):
                for quality in (1, 37, 75, 96, 100):
                    yield w, h, fmt, stride, quality
    for _ in range(2):
        yield 257, 193, 5, 257 * 3, 90


def check_gradient(pixels):
    """Bound the JPEG loss against the original RGB input, including channel order."""
    error = 0
    for i, (b, g, r) in enumerate(struct.iter_unpack("BBB", pixels)):
        y, x = divmod(i, 257)
        light = (x * 3 + y * 5) % 32 + ((x // 8 + y // 8) % 2) * 22
        error += abs(r - (20 + x * 175 // 257 + light))
        error += abs(g - (10 + y * 175 // 193 + light))
        error += abs(b - (190 - x * 130 // 257 + light))
    if error >= 10 * len(pixels):
        raise ValueError("unexpected JPEG gradient error or swapped channels")


def validate(work):
    """Reconstruct every displayed BGR-to-RGB565 conversion and its untouched border."""
    info = json.loads((work / "frame.json").read_text())
    pages = bytearray(b"\x31" * (info["screens"] * 960000))
    count = encoded = transfers = 0
    restarted = []
    with (work / "jpeg.bin").open("rb") as capture:
        for case in cases(info["width"], info["height"]):
            w, h, fmt, stride, quality, page, x, y, length = struct.unpack("<9I", capture.read(36))
            if (w, h, fmt, stride, quality) != case:
                raise ValueError(f"unexpected JPEG case {count}, expected {case}")
            if page >= info["screens"] or x + w + 4 > 800 or y + h + 4 > 600:
                raise ValueError(f"JPEG tile {count} outside desktop")
            jpeg = capture.read(length)
            if len(jpeg) != length or not jpeg.startswith(b"\xff\xd8") or not jpeg.endswith(b"\xff\xd9"):
                raise ValueError(f"invalid JPEG stream at {count}")
            bgr = capture.read(3 * w * h)
            if len(bgr) != 3 * w * h:
                raise ValueError(f"incomplete JPEG scanlines at {count}")
            if count < info["count"]:
                encoded += length
                transfers += (length + 4095) // 4096
            else:
                if b"\xff\xdd\x00\x04\x00\x07" not in jpeg or b"\xff\xd0" not in jpeg:
                    raise ValueError("missing seven-MCU restart interval or marker")
                restarted.append((length, bgr))
            for row in range(h):
                dest = (page * 600 + y + row + 2) * 1600 + (x + 2) * 2
                scan = bgr[row * 3 * w:(row + 1) * 3 * w]
                for b, g, r in struct.iter_unpack("BBB", scan):
                    struct.pack_into("<H", pages, dest, ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3))
                    dest += 2
            count += 1
        if capture.read(1) or encoded != info["encodedBytes"] or not (
                transfers == info["inputBuffers"] == info["outputBuffers"]):
            raise ValueError("JPEG byte or transfer totals disagree")
    (standard, first), (optimized, second) = restarted
    if first != second or standard <= optimized:
        raise ValueError("Huffman optimization changed pixels or did not reduce size")
    check_gradient(first)
    if (work / "desktop.raw").read_bytes() != pages:
        raise ValueError("displayed RGB565 pixels or JPEG tile borders differ")
    print(f"{count} JPEGs rendered on {info['screens']} guarded pages. "
          f"Restart streams {standard} and {optimized} bytes, {info['errors']} error paths verified.")


if __name__ == "__main__":
    image_probe.run(__file__, "CDSJpegImage", 3, sites=SITES,
                    extra_files=("jpeg.bin", "jpeg-write.bin"), validate=validate)
