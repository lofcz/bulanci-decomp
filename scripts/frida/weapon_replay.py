"""Compare animation-driven weapons in the retail and standalone training game.

Run python scripts/frida/weapon_replay.py after scripts/build_game.py.
Both programs use private Wine prefixes, identical DirectInput events and
the same pickup sequence. Captures contain complete displayed RGB565 frames.
"""

import argparse
import os
from pathlib import Path
import struct
import sys

import display_loop as display


SITES = {
    "pickup": 0x41EBA0, "dispatchWeapon": 0x420650, "decrement": 0x417500,
    "playSound": 0x4179A0, "post": 0x42F390, "actorEvent": 0x420D40,
    "shot": 0x41EDF0, "mine": 0x41CB70, "addEntity": 0x41A390,
    "bitmap": 0x419130, "destroyMine": 0x41C010, "frameTime": 0x4212B0,
}


def verify_weapons(directory):
    """Check that matching screens include the intended shots and HUD changes."""
    import match_leaf as leaf
    from eh.funcinfo import PEReader

    reference = PEReader(leaf.reference_image())
    offsets = {2: 0x4827D4, 4: 0x4829D0, 5: 0x4829B0}
    frames = [row for row in display.timeline(directory) if "sha256" in row]

    def hud(frame):
        # The local player's weapon icon and ammo strip occupy the first panel.
        pixels = (directory / display.frame_name(frames[frame - 1])).read_bytes()
        return b"".join(pixels[i:i + 208] for i in range(540 * 1600, 600 * 1600, 1600))

    ammo, created, visible, expired = {}, {}, set(), set()
    burst, completed = set(), []
    posted, handled = [], []
    for row in frames:
        frame = row["frame"]
        for action in row["weapons"]["actions"]:
            op, kind = action["op"], action["kind"]
            if kind not in offsets:
                continue
            if op == "pickup":
                ammo[kind] = action["ammo"]
            elif op == "ammo":
                if ammo[kind] != action["before"] or action["after"] != action["before"] - 1:
                    raise ValueError(f"invalid ammunition transition {action}")
                ammo[kind] = action["after"]
                if hud(frame - 1) == hud(frame):
                    raise ValueError(f"missing ammunition update on frame {frame}")
            elif op == "post":
                if ammo[kind] or not completed or completed[-1] != kind:
                    raise ValueError(f"depletion message with ammunition remaining {action}")
                posted.append(kind)
            elif op == "handled":
                if action["equipped"] == kind or hud(frame - 1) == hud(frame):
                    raise ValueError(f"empty weapon remained on screen {action}")
                handled.append(kind)
            elif op == "notify":
                if action["time"] == 0xffff:
                    if "created" in action:
                        raise ValueError("the end-of-animation notification spawned a shot")
                    completed.append(kind)
                    continue
                entity = action["created"]
                direction = action["facing"]
                delta = struct.unpack("<ii", reference.read(offsets[kind] + 8 * direction, 8))
                expected = [n + d for n, d in zip(action["position"], delta)]
                if action.get("added") != 1 or entity["position"] != expected:
                    raise ValueError(f"incorrect entity insertion or origin {action}")
                if kind != 2:
                    shot_type = 2 if kind == 5 else 3 + action["time"]
                    if (entity["facing"], entity["origin"], entity["type"]) != (direction, expected, shot_type):
                        raise ValueError(f"incorrect projectile {action}")
                    if kind == 4:
                        burst.add((direction, action["time"]))
                        sound = 3 if action["time"] < 3 else 4
                    else:
                        sound = 7
                    if action.get("sound") != sound:
                        raise ValueError(f"incorrect shot sound {action}")
                created[entity["id"]] = kind
                if entity.get("expired"):
                    expired.add(entity["id"])
        visible.update(v["id"] for v in row["weapons"]["visible"] if v["count"])
    if set(ammo) != set(offsets) or any(ammo.values()) or posted != [4, 5, 2] or handled != posted:
        raise ValueError(f"incomplete weapon depletion {ammo}, posted {posted}, handled {handled}")
    if burst != {(direction, time) for direction in range(4) for time in range(4)}:
        raise ValueError(f"incomplete directional burst coverage {burst}")
    if visible != created.keys() - expired or {created[i] for i in visible} != set(offsets):
        raise ValueError(f"missing displayed projectiles or mine {visible}")
    print(f"{len(visible)} entities visible through final composition, {len(expired)} hits at the muzzle. "
          f"Depletion events and HUD transitions agree for weapon kinds {handled}.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, default=display.ROOT / "build/native/bulanci.exe")
    parser.add_argument("--output", type=Path, default=display.ROOT / "build/verify/weapons")
    args = parser.parse_args()
    sys.path.insert(0, str(display.ROOT / "scripts"))
    native = args.native.read_bytes()
    sites = display.addresses(native, args.native.with_suffix(".map"), True, SITES)
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    display.run_pair(native, sites, runtime, args.output, {
        "training": True, "weapons": True, "interval": 20, "presentInterval": 50, "frames": 336,
        # Move away from the lower edge, then fire in each direction.
        "scanCodes": [0xc8, 0xc8, 0xcb, 0x39, 0xc8, 0x39, 0xcd, 0x39,
                      0xd0, 0x39, 0xcb, 0x39, 0x39, 0x39, 0xc8],
    })
    verify_weapons(args.output / "reference")


if __name__ == "__main__":
    main()
