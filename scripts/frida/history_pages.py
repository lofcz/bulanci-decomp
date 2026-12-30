"""Exercise the history tab and all four page navigation buttons in each game."""

import argparse
import os
from pathlib import Path

import display_loop as display


SITES = {
    "connect": display.TRAINING_SITES["connect"], "loadHistory": 0x422F70, "callExport": 0x438C40,
    "children": 0x4217E0, "labels": 0x422B00, "boxes": 0x422BC0, "images": 0x423530,
    "movies": 0x423820, "colors": 0x421750,
}
FIRST, PREVIOUS, NEXT, LAST = 276, 293, 309, 328
WM_LBUTTONDOWN, WM_LBUTTONUP = 0x201, 0x202
PAGE_BOUNDS = (232, 37, 761, 505)
PAGE_SETTLE_FRAMES = 12
REST = [170, 555]
CZECH = 1


def navigation():
    positions = [REST] * 65
    clicks = []

    def click(x, y, settle):
        for message in (WM_LBUTTONDOWN, WM_LBUTTONUP):
            positions.extend([[x, y]] * 4)
            clicks.append([len(positions), message])
        positions.extend([REST] * settle)

    click(59, 146, 26)
    for button in (NEXT, NEXT, PREVIOUS, LAST, FIRST):
        click(button, 521, PAGE_SETTLE_FRAMES + 2)
    return dict(training=False, interval=20, frames=len(positions) + 1, positions=positions, clicks=clicks)


def page_contents(frame):
    if len(frame) != 800 * 600 * 2:
        raise ValueError("incomplete RGB565 menu frame")
    left, top, right, bottom = PAGE_BOUNDS
    return b"".join(frame[2 * (800 * y + left):2 * (800 * y + right)] for y in range(top, bottom))


def verify_pages(rows, read_frame):
    pages = [row for row in rows if row.get("event") == "page"]
    if [page["index"] for page in pages] != [0, 1, 2, 1, 2, 0]:
        raise ValueError("history navigation sequence is incomplete")
    images = {}
    for page in pages:
        index = page["index"]
        if page["exports"] != [[0, 1, CZECH]]:
            raise ValueError(f"wrong page export or language on page {index}")
        count = sum(page[k] for k in ("labels", "boxes", "images", "movies"))
        if not page["labels"] or not page["colors"] or count != page["children"]:
            raise ValueError(f"missing history widgets on page {index}")
        if bool(page["movies"]) != (index > 0):
            raise ValueError(f"wrong movie controls on page {index}")
        contents = page_contents(read_frame(page["frame"] + PAGE_SETTLE_FRAMES))
        if images.setdefault(index, contents) != contents:
            raise ValueError(f"history page {index} changed on revisit")
    if len(set(images.values())) != len(images):
        raise ValueError("different page scripts left identical content on screen")


def main():
    args = display.parse_build_args(argparse.ArgumentParser(description=__doc__), "history")
    native = args.native.read_bytes()
    sites = display.addresses(native, args.native.with_suffix(".map"), extra_sites=SITES)
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    display.run_pair(native, sites, runtime, args.output, navigation(), Path(__file__).with_suffix(".js"))
    for label in ("reference", "native"):
        work = args.output / label
        verify_pages(display.timeline(work), lambda n: (work / f"menu-{n:02}.raw").read_bytes())
    print("All history pages matched through next, previous, last and first.")


if __name__ == "__main__":
    main()
