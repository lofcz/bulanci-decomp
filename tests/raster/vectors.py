"""Deterministic little-endian records for the engine blitters and original game probe."""

import hashlib
import random
import struct
import sys

# Two rectangles, slot, offsets, strides, key, opacity and mask stride.
# Then two 1024-byte pixel planes, two 256-color palettes and 192 mask bytes.
size = 4352
bits = (1, 2, 4, 8, 16, 24, 32)
rng = random.Random(0x43CE50)


def job(mode, s, d, i):
    buf = bytearray(rng.randbytes(size))
    slot = mode * 64 + s * 8 + d
    w = 1 if i == 0 else 2 + i % 14
    h = 1 + (i // 3) % 4
    x, y = i % 8, (i >> 1) % 3
    a, b = (i >> 1) % 7, (i >> 2) % 3
    sp = (99 + i % 23) * (-1 if i & 1 else 1)
    dp = (97 + i % 17) * (-1 if i & 2 else 1)
    mp = (25 + i % 7) * (-1 if i & 4 else 1)
    to = 64 + 9 + i % 4 + max(-5 * dp, 0)
    fr = 1088 + 7 + i % 5 + max(-5 * sp, 0)
    if mode == 0 and s == d and i % 4:
        sp, fr = dp, to
        if i % 4 == 1:
            a, b = x + 1, y
        elif i % 4 == 2:
            a, b = x, min(y + 1, 2)
        else:
            a, b, fr = x, y, to + 1
    mask = 4160 + max(-5 * mp, 0)
    for row in range(h):
        for col in range(w):
            buf[mask + (y + row) * mp + x + col] = (i, 0, 255, 1, 127, 128, 254)[col % 7]
    n = bits[s]
    pos = fr + y * sp + (x * n // 8)
    if n < 8:
        raw = (buf[pos] >> (8 - n - (x * n) % 8)) & ((1 << n) - 1)
    else:
        raw = int.from_bytes(buf[pos : pos + n // 8], "little")
    if s >= 4 and d == 3:
        rgb = raw & 0xFFFFFF
        if s == 4:
            rgb = ((raw & 0xF800) << 8) | ((raw & 0x7E0) << 5) | ((raw & 31) << 3)
        if i % 4 != 3:
            struct.pack_into("<I", buf, 3136 + 255 * 4, rgb)
        if i % 4 == 0:
            struct.pack_into("<I", buf, 3136 + 7 * 4, rgb)
    if s < 4:
        struct.pack_into(
            "<I",
            buf,
            2112 + 4 * raw,
            [0, 0xFFFFFFFF, 0x800000FF, 0x00FF0000, 0x0000FF00, 0x7FABCDEF][i % 6],
        )
    key = raw if i % 3 == 0 else 0xFFFFFFFF
    opacity = i * 0x10101
    struct.pack_into(
        "<8i3I2i2Ii",
        buf,
        0,
        a,
        b,
        a + w,
        b + h,
        x,
        y,
        x + w,
        y + h,
        slot,
        to,
        fr,
        sp,
        dp,
        key,
        opacity,
        mp,
    )
    return buf


def all_slots():
    for mode in range(5):
        for s in range(7):
            for d in range(4 if mode else 3, 7):
                for i in range(256 if mode >= 2 else 64):
                    yield job(mode, s, d, i)


def overlaps():
    # One shared plane with a 96-byte pitch and six addressable rows. Vary
    # the copy direction in both axes, including writes into later source rows.
    for mode in range(5):
        for fmt in range(4 if mode else 3, 7):
            slot = mode * 64 + fmt * 9
            for pitch in (96, -96):
                plane = 64 + max(-5 * pitch, 0)
                for width in (2, 3, 4, 5, 7, 8, 15, 17):
                    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1),
                                   (1, 1), (-1, 1), (1, -1), (-1, -1)):
                        data = bytearray(rng.randbytes(size))
                        x, y = 1 + dx, 1 + dy
                        struct.pack_into("<8i3I2i2Ii", data, 0,
                                         x, y, x + width, y + 4, 1, 1, 1 + width, 5,
                                         slot, plane, plane, pitch, pitch, 0xffffffff,
                                         0xb3b3b3, 32 if pitch > 0 else -32)
                        yield data


def mixed():
    for s in range(7):
        for d in range(4, 7):
            for alpha in range(256):
                for band in range(4):
                    data = job(4, s, d, alpha)
                    offsets = struct.unpack_from("<8i3I2i2Ii", data)
                    to, fr, sp, dp, mp = (
                        offsets[9],
                        offsets[10],
                        offsets[11],
                        offsets[12],
                        offsets[15],
                    )
                    x = (alpha + band) % 8
                    struct.pack_into("<8i", data, 0, 3, 1, 19, 5, x, 2, x + 16, 6)
                    # Avoid every key hit so each coverage value reaches the blend.
                    struct.pack_into("<II", data, 52, 0xFFFFFFFF, alpha | 0x7F330000)
                    for row in range(4):
                        pos = 4160 + max(0, -5 * mp) + (2 + row) * mp + x
                        start = band * 64 + row * 16
                        data[pos : pos + 16] = bytes(range(start, start + 16))
                        if s == 6:
                            for col in range(16):
                                idx = fr + (row + 2) * sp + 4 * (x + col)
                                data[idx + 3] = 0x80
                        for col in range(16):
                            idx = to + (row + 1) * dp + (3 + col) * (d - 2)
                            data[idx] = 0 if col % 2 else 255
                    yield data


# SHA-256 of every byte returned by the original PE, including padding.
cases = [
    (all_slots, 19264, "e8e97e1b86832681a4db0a53653f64058838a9b694121a2ea32763d41bb4da31"),
    (mixed, 21504, "075e1a4b74262560c593f0448ab3d01582b0fa946d3528bf0944fa6938c1fe25"),
    (overlaps, 2048, "17872aee2d84529ae4204139e9bcdef344851183291230ac4dc4947b8bcf34de"),
]


def generate():
    for make, _, _ in cases:
        rng.seed(0x43CE50)
        for record in make():
            sys.stdout.buffer.write(record)


def check():
    for make, count, expected in cases:
        digest = hashlib.sha256()
        for i in range(count):
            record = sys.stdin.buffer.read(size)
            if len(record) != size:
                raise SystemExit(f"Short output for {make.__name__} at {i}")
            digest.update(record)
        if digest.hexdigest() != expected:
            raise SystemExit(f"Mismatch in {make.__name__}, got {digest.hexdigest()}")
        print(f"{make.__name__} passed {count} records")
    if sys.stdin.buffer.read(1):
        raise SystemExit("Unexpected trailing data")


if __name__ == "__main__":
    {"generate": generate, "check": check}[sys.argv[1]]()
