"""Replay all eight lobby colors on the original and the standalone VC8 link."""

import argparse
import os
from pathlib import Path
import struct
import sys

import display_loop

ROOT = display_loop.ROOT
SITES = {"palette": 0x413C50, "connect": display_loop.TRAINING_SITES["connect"]}


def selection(colors=(1, 2, 3, 4, 5, 6, 7, 0)):
    positions, clicks = [], []

    def click(x, y, hold, pause):
        for message in (0x201, 0x202):
            positions.extend([[x, y]] * hold)
            clicks.append([len(positions), message])
        positions.extend([[x, y]] * pause)

    positions.extend([[200, 125]] * 75)
    click(287, 198, 10, 47)
    click(304, 529, 10, 20)
    for index in colors:
        click(271 + 20 * (index % 4), 67 + 15 * (index // 4), 2, 8)
    return dict(training=False, interval=16, frames=len(positions) + 1,
                positions=positions, clicks=clicks)


def rgb565(pixel):
    return ((pixel >> 8) & 0xF800) | ((pixel >> 5) & 0x7E0) | ((pixel >> 3) & 0x1F)


def expected_palette(base, tint):
    colors = list(base)
    for index in range(112, 152):
        step = index - 127
        colors[index] = 0
        for shift in (0, 8, 16):
            channel = (tint >> shift) & 255
            if step < 0:
                value = channel + (255 - channel) * -step // 15
            else:
                value = channel - channel * step // 24
            colors[index] |= value << shift
    return colors


def verify(work, base, tints):
    events = [row for row in display_loop.timeline(work) if row.get("event") == "palette"]
    seen = []
    previous = None
    for row in events:
        index = row["index"]
        if not 0 <= index < len(tints):
            raise ValueError(f"unselectable player color {index}")
        expected = expected_palette(base, tints[index])
        if row["entries"] != expected:
            raise ValueError(f"palette mismatch for color {index}")
        if seen and seen[-1] == index:
            continue
        seen.append(index)
        frame = row["frame"] + 5
        raw = (work / f"menu-{frame:02}.raw").read_bytes()
        pixels = memoryview(raw).cast("H")
        target = rgb565(tints[index])
        area = (y * 800 + x for y in range(118, 166) for x in range(274, 331))
        if not any(pixels[p] == target and (previous is None or previous[p] != target) for p in area):
            raise ValueError(f"color {index} missing from displayed portrait at frame {frame}")
        previous = pixels
    if seen != [0, 1, 2, 3, 4, 5, 6, 7, 0]:
        raise ValueError(f"incomplete lobby selections {seen}")
    print(f"{work.name}: all eight player palettes and displayed portraits verified")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, default=ROOT / "build/native/bulanci.exe")
    parser.add_argument("--output", type=Path, default=ROOT / "build/verify/player-colors")
    args = parser.parse_args()
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf
    from eh.funcinfo import PEReader
    original = PEReader(leaf.reference_image())
    base = struct.unpack("<256I", original.read(0x4AEB20, 1024))
    tints = struct.unpack("<8I", original.read(0x4AEF24, 32))
    native = args.native.read_bytes()
    sites = display_loop.addresses(native, args.native.with_suffix(".map"), extra_sites=SITES)
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    display_loop.run_pair(native, sites, runtime, args.output, selection(), Path(__file__).with_suffix(".js"))
    for label in ("reference", "native"):
        verify(args.output / label, base, tints)


if __name__ == "__main__":
    main()
