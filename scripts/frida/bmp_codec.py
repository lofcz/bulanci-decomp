"""Compare BMP streams and complete RGB565 blits in the supplied PE and linked game.

Run python scripts/frida/bmp_codec.py [build/native/bulanci.exe] after build_game.py.
Uses the windowed x86 Wine/Frida runtime described in trace_leaf.sh. Use --frame
to retain the displayed 800x600 RGB565 image.
"""

import argparse
import hashlib
import io
from itertools import product
import json
import os
from pathlib import Path
import queue
import struct
import subprocess
import sys
import tempfile


SCRIPT = Path(__file__).resolve()
ROOT = SCRIPT.parents[2]
BITS = (1, 2, 4, 8, 16, 24, 32)
PREFIX = bytes((10, 12, 14, 16, 18))
FRAME_GUARD = b"\x31"
STREAM_GUARD = b"\x7d" * 16
FILLS = (0x55, 0xaa)
SITES = dict(cast=0x42e9f0, stream=0x430c50, init=0x430d60, buffer=0x430a70,
             image=0x437290, allocate=0x436f40, blit=0x4368d0, render=0x42bc00,
             bmp=0x4326e0, load=0x4320c0, save=0x432440, palette=0x4360d0, color=0x4360f0,
             heap=0x42f6f0, unlock=0x429930, flush=0x42bae0, blitResult=0x42a550)


def pitch(width, bits):
    return (width * bits + 31) // 32 * 4


def header(w, h, bits, palette, dib=40, used=0):
    size = pitch(w, bits) * h
    offset = 14 + dib + len(palette)
    return (struct.pack("<2sIHHI", b"BM", offset + size, 0, 0, offset)
            + struct.pack("<IiiHHIIiiII", dib, w, h, 1, bits, 0, size, 0, 0, used, 0)
            + bytes(dib - 40) + palette)


def fixtures():
    cases = [(f, w, packed, 0) for f, w, packed in
             product(range(7), (1, 3, 7, 9, 16, 19, 31, 32, 33), (False, True))]
    cases += [(f, w, False, colors) for (f, colors), w in product(((1, 3), (2, 7), (3, 13)), (3, 19, 32))]
    # Exercise every palette entry, including the reserved fourth byte.
    cases += [(3, 257, packed, 0) for packed in (False, True)]
    # Every possible RGB555 input word and every possible in-memory RGB565 word.
    cases += [(4, 256, packed, 0) for packed in (False, True)]
    left = top = band = 0
    for i, (f, w, packed, custom) in enumerate(cases):
        h = 256 if w == 256 else 3 + i % 3
        bits = BITS[f]
        colors = custom or (1 << bits if bits <= 8 else 0)
        palette = b"".join(bytes(((j * 139 + 11) & 255, (j * 51 + 27) & 255, (j * 93 + 4) & 255,
                                  j if w == 257 else 0))
                           for j in range(colors))
        stride = (w * bits + 7) // 8 if packed else pitch(w, bits)
        rows = []
        for y in range(h):
            # Nonzero padding distinguishes pass-through rows from rebuilt rows.
            row = bytearray([0x90 + y % 16] * stride)
            if w == 256:
                row[:] = struct.pack("<256H", *range(y * 256, (y + 1) * 256))
            elif colors:
                for x in range(w):
                    byte, bit = divmod(x * bits, 8)
                    shift = 8 - bits - bit
                    row[byte] &= ~(((1 << bits) - 1) << shift)
                    row[byte] |= ((x * 5 + 3 * y + i) % colors) << shift
            else:
                for j in range(w * bits // 8):
                    row[j] = (j * 113 + 9 * y + 17 * i + 5) & 255
            rows.append(bytes(row))
        offset = 0 if packed else (0, 7, 19)[i % 3]
        if packed:
            data = b"".join(rows)
        else:
            dib = (40, 56, 108, 124)[i // 2 % 4]
            data = (b"P" * offset + header(w, h, bits, palette, dib, custom or (colors if i % 3 == 0 else 0))
                    + b"".join(reversed(rows)))
        length = len(PREFIX) + 54 + len(palette) + h * pitch(w, min(bits, 24))
        tiles = []
        for _ in range(1 if custom else 2):
            if left + w + 4 > 800:
                left, top, band = 0, top + band, 0
            if top + h + 4 > 600:
                raise ValueError("BMP fixtures exceed the backbuffer")
            tiles.append([left, top])
            left += w + 4
            band = max(band, h + 4)
        yield dict(format=f, width=w, height=h, packed=packed, custom=custom, offset=offset,
                   input=list(data), palette=list(palette), length=length, tiles=tiles), rows


def convert16(row, width, load):
    result = bytearray(row)
    for x, word in enumerate(struct.unpack_from(f"<{width}H", row)):
        upper = (word & 0x7fe0) << 1 if load else (word & 0xffc0) >> 1
        struct.pack_into("<H", result, 2 * x, upper | (word & 31))
    return bytes(result)


def encoded_row(row, width, bits, fill):
    if bits == 16:
        row = convert16(row, width, False)
    elif bits == 32:
        row = b"".join(row[j:j + 3] for j in range(0, 4 * width, 4))
        bits = 24
    elif len(row) % 4 == 0:
        return row  # Direct writes preserve the source's unused bits and padding.

    # Conversion writes only pixels into a temporary row or image.
    count, remainder = divmod(width * bits, 8)
    visible = row[:count]
    if remainder:
        unused = (1 << (8 - remainder)) - 1
        visible += bytes([(row[count] & ~unused) | (fill & unused)])
    return visible.ljust(pitch(width, bits), bytes([fill]))


def frame565(rows, width, bits, palette):
    """Reconstruct every displayed pixel plus the unpainted two-pixel border."""
    stride = pitch(width + 4, 16)
    frame = bytearray(FRAME_GUARD * (stride * (len(rows) + 4)))
    for y, row in enumerate(rows):
        for x in range(width):
            if bits <= 8:
                byte, bit = divmod(x * bits, 8)
                index = (row[byte] >> (8 - bits - bit)) & ((1 << bits) - 1)
                b, g, r = palette[index * 4:index * 4 + 3]
            elif bits == 16:
                pixel, = struct.unpack_from("<H", row, x * 2)
            else:
                offset = x * bits // 8
                b, g, r = row[offset:offset + 3]
            if bits != 16:
                pixel = (r >> 3) << 11 | (g >> 2) << 5 | (b >> 3)
            struct.pack_into("<H", frame, (y + 2) * stride + 4 + x * 2, pixel)
    return bytes(frame)


def validate(cases, results, raw, displayed, native):
    capture = io.BytesIO(raw)
    canvas = bytearray(FRAME_GUARD * (800 * 600 * 2))
    for i, ((c, source), states) in enumerate(zip(cases, results, strict=True)):
        w, h, f = c["width"], c["height"], c["format"]
        palette = bytes(c["palette"])
        bits = BITS[f]
        label = f"case {i} ({w}x{h}, {bits}bpp, packed={c['packed']})"

        def check(field, actual, expected):
            if actual != expected:
                diff = next((j for j, (a, b) in enumerate(zip(actual, expected)) if a != b),
                            min(len(actual), len(expected)))
                raise ValueError(f"{label} mismatch in {field} at {diff}")

        def snapshot(index, fmt, rows):
            colors = len(palette) // 4 or 1 << min(BITS[fmt], 24)
            check("image", states[index], [w, h, fmt, len(rows[0]), colors])
            check("palette", capture.read(len(palette)), palette)
            check("plane", capture.read(len(rows[0]) * h), b"".join(rows))
            expected = frame565(rows, w, BITS[fmt], palette)
            frame = capture.read(len(expected))
            check("RGB565 frame and guards", frame, expected)
            left, top = c["tiles"][index]
            stride = pitch(w + 4, 16)
            for y in range(h + 4):
                offset = (top + y) * 1600 + left * 2
                width = 2 * (w + 4)
                canvas[offset:offset + width] = expected[y * stride:y * stride + width]

        if len(states) != len(c["tiles"]):
            raise ValueError(f"{label} unexpected snapshot count {len(states)}")
        if bits == 16 and not c["packed"]:
            source = [convert16(row, w, True) for row in source]
        snapshot(0, f, source)
        out_bits = min(bits, 24)
        prefix = PREFIX + header(w, h, out_bits, palette)
        for fill in FILLS:
            check("stream prefix, BMP headers and palette", capture.read(len(prefix)), prefix)
            encoded = [capture.read(pitch(w, out_bits)) for _ in range(h)][::-1]
            check("stream end guard", capture.read(len(STREAM_GUARD)), STREAM_GUARD)
            for y, (row, actual) in enumerate(zip(source, encoded)):
                expected = encoded_row(row, w, bits, 0 if native else fill)
                check(f"encoded row {y} with heap fill {fill:#04x}", actual, expected)
        if not c["custom"]:
            if bits == 16:
                encoded = [convert16(row, w, True) for row in encoded]
            snapshot(1, min(f, 5), encoded)
    if capture.read(1):
        raise ValueError("unexpected trailing capture bytes")
    if displayed != canvas:
        raise ValueError("displayed frame differs from the guarded BMP renders")


def observe():
    import frida
    sys.path.insert(0, str(SCRIPT.parent))
    from dirty_rects import presented_frame

    events = queue.Queue()
    pid = frida.spawn([str(Path.cwd() / "bulanci.exe")], cwd=str(Path.cwd()))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda reason, *_: events.put(({"type": reason}, None)))
        source = "const sites = " + Path("sites.json").read_text() + ";\n"
        script = session.create_script(source + SCRIPT.with_suffix(".js").read_text())
        script.on("message", lambda event, pixels: events.put((event, pixels)))
        script.load()
        frida.resume(pid)
        event, pixels = events.get(timeout=130)
        if event.get("payload") == "rendered":
            script.post({"type": "present"})
            event, pixels = events.get(timeout=130)
        if event["type"] != "send":
            raise RuntimeError(event.get("stack", event))
        state = event["payload"]
        frame = presented_frame(Path("Xvfb_screen0"), state, pixels)
        script.post({"type": "captured"})
        Path("display.raw").write_bytes(frame)
        Path("rows.json").write_text(json.dumps(state["results"]))
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def probe(work, cases, image, sites):
    import match_leaf as leaf

    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    env = dict(os.environ, WINEDEBUG="-all", WINEPREFIX=str(runtime / "wine"), LIBGL_ALWAYS_SOFTWARE="1")
    work.mkdir()
    (work / "bulanci.exe").write_bytes(image)
    (work / "inputs.json").write_text(json.dumps(dict(fills=FILLS, cases=[c for c, _ in cases])))
    (work / "sites.json").write_text(json.dumps(sites))
    subprocess.run(["flock", "-o", runtime / "trace.lock", "xvfb-run", "-a", "-s",
                    "-screen 0 1280x1024x16 -nocursor -fbdir .",
                    "wine", runtime / "python.exe", "-B", leaf.winpath(SCRIPT), "--capture"],
                   env=env, cwd=work, check=True)
    return (json.loads((work / "rows.json").read_text()), (work / "capture.raw").read_bytes(),
            (work / "display.raw").read_bytes())


def main():
    if sys.argv[1:] == ["--capture"]:
        observe()
        return
    sys.path.insert(0, str(ROOT / "scripts"))
    import check_matches
    import match_leaf as leaf
    from native_registration import symbols

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("native", type=Path, nargs="?", default=ROOT / "build/native/bulanci.exe")
    parser.add_argument("--frame", type=Path, help="save the displayed RGB565 frame")
    args = parser.parse_args()
    native = args.native.read_bytes()
    linked = symbols(native, args.native.with_suffix(".map"))
    names = {va: row["symbol"] for va, row in check_matches.submissions().items()}
    # The two original conversion loops lack exact C++ matches.
    names[0x4320c0] = "?Deserialize@CDSBmpImage@@UAEXPAVIDSStream@@@Z"
    names[0x432440] = "?Serialize@CDSBmpImage@@UAEXPAVIDSStream@@@Z"
    original_sites = {key: va - 0x400000 for key, va in SITES.items()}
    linked_sites = {key: linked[names[va]] for key, va in SITES.items()}
    cases = list(fixtures())
    with tempfile.TemporaryDirectory() as tmp:
        original = probe(Path(tmp) / "original", cases, leaf.reference_image(), original_sites)
        validate(cases, *original, native=False)
        candidate = probe(Path(tmp) / "linked", cases, native, linked_sites)
        validate(cases, *candidate, native=True)
    if candidate[2] != original[2]:
        raise ValueError("RGB565 renders differ between builds")
    if args.frame:
        args.frame.write_bytes(candidate[2])
    print("Native SHA-256", hashlib.sha256(native).hexdigest())
    print(f"{len(cases)} BMP cases and {sum(map(len, candidate[0]))} displayed RGB565 tiles agree. "
          "Original temporary padding and unused bits track both heap fills. Native clears them.")
    print("RGB565 SHA-256", hashlib.sha256(candidate[2]).hexdigest())


if __name__ == "__main__":
    main()
