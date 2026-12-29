"""Compare animation-driven weapons in the retail and standalone training game.

Run python scripts/frida/weapon_replay.py after scripts/build_game.py.
Use --blast to compare contact and remote detonation at the same mine site.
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
BLAST_SITES = {
    "arm": 0x41C0D0, "detonate": 0x41E070, "blast": 0x41CE30,
    "blastTime": 0x41EFE0, "areaDamage": 0x41E140, "hit": 0x417E80,
    "death": 0x419A00, "detach": 0x4165B0, "unregister": 0x419CA0, "freeView": 0x4245C0,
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


def verify_blast(directory, remote):
    """Follow a planted mine through arming, damage, fading and respawn."""
    frames = [r for r in display.timeline(directory) if "blast" in r]
    events = [(r, e) for r in frames for e in r["blast"]["events"]]

    def once(op):
        found = [(r, e["args"]) for r, e in events if e["op"] == op]
        if len(found) != 1:
            raise ValueError(f"expected one {op} event, got {len(found)}")
        return found[0]

    def pixels(row):
        return memoryview((directory / display.frame_name(row)).read_bytes()).cast("H")

    def visible(row, kind):
        return sum(v["count"] for v in row["weapons"]["visible"] if v["kind"] == kind)

    placed, = [r for r in frames if any(a.get("created") for a in r["weapons"]["actions"])]
    arm, _ = once("arm")
    start, (origin, owner) = once("blast")
    trigger, (position,) = once("detonate")
    damage, (area,) = once("damage")
    death, _ = once("death")
    if arm["tick"] - placed["tick"] != 2000 or not visible(placed, 2):
        raise ValueError("the mine did not appear and arm after two seconds")
    if owner or trigger is not start or not visible(start, "blast") or not visible(start, "actor"):
        raise ValueError("missing local detonation or initial visible spark")
    fired = [a["kind"] for a in start["weapons"]["actions"] if a["op"] == "fire"]
    if (remote and (fired != [3] or start["tick"] <= arm["tick"])) or (not remote and start is not arm):
        raise ValueError("wrong mine trigger")
    times = [(r, e["args"][0]) for r, e in events if e["op"] == "time"]
    if [t for _, t in times] != [0, 0xffff] or times[0][0] is not damage or death is not damage:
        raise ValueError("unexpected blast animation or damage timing")
    if not any(e["op"] == "hit" and e["args"][:2] == [0, 0] for _, e in events):
        raise ValueError("missing hit on the mine owner")
    released = {}
    for kind in ("mine", "blast", "death"):
        lifetime = [(r, e["op"]) for r, e in events if e["args"] == [kind]]
        expected = ["unregister", "freeView", "released"]
        if kind != "death":
            expected.insert(0, "detach")
        if [op for _, op in lifetime] != expected:
            raise ValueError(f"incomplete {kind} lifetime")
        released[kind] = lifetime[-1][0]
    terminal = times[-1][0]
    if not (start["tick"] < damage["tick"] < terminal["tick"] < released["blast"]["tick"]
            < released["death"]["tick"] < frames[-1]["tick"]):
        raise ValueError("blast did not finish before respawn")
    if not visible(terminal, "death") or not visible(released["blast"], "death"):
        raise ValueError("missing death animation under the fading blast")
    left, top, right, bottom = area
    region = [800 * y + x for y in range(top, bottom) for x in range(left, right)]
    background = pixels(frames[-1])

    def contrast(row):
        image = pixels(row)
        return sum(abs(((image[i] >> shift) & mask) - ((background[i] >> shift) & mask))
                   for i in region for shift, mask in ((0, 31), (5, 63), (11, 31)))

    # The fading animation still covers much of the region on its final frame.
    # Measure distance from the cleared RGB565 scene as well as sprite coverage.
    peak = max(frames, key=lambda row: visible(row, "blast"))
    if not (0 < visible(start, "blast") < visible(damage, "blast") < visible(peak, "blast")
            and visible(terminal, "blast") and 0 < contrast(terminal) < contrast(peak)):
        raise ValueError("missing blast growth or fade")
    initial = pixels(frames[0])
    x, y, right, bottom = origin
    if any(initial[i] != background[i] for j in range(y, bottom)
           for i in range(800 * j + x, 800 * j + right)):
        raise ValueError("the mine site did not return to its original appearance")
    for kind, layer in (("blast", "blast"), ("death", "death"), ("mine", 2)):
        if any(visible(r, layer) for r in frames if r["tick"] >= released[kind]["tick"]):
            raise ValueError(f"{kind} still drawn after release")
    for r in (terminal, released["blast"], released["death"]):
        image = pixels(r)
        if sum(image[i] != background[i] for i in region) > visible(r, "death") + visible(r, "blast"):
            raise ValueError(f"unexplained pixels after blast on frame {r['frame']}")
    sample = damage["blast"]["sample"]
    image = pixels(damage)
    if not sample or len(sample) != visible(damage, "blast"):
        raise ValueError("incomplete blast sample at the damage callback")
    for i, before, under in sample:
        if (before if under is None else under) != background[i] or image[i] == before:
            raise ValueError(f"blast does not resolve to the cleared scene at {i % 800}, {i // 800}")
    print(f"Mine at {origin}, player at {position}. Blast visible from frame {start['frame']} "
          f"through {terminal['frame']}, death animation cleared by {released['death']['frame']}.")
    return {i: (background[i], before, image[i]) for i, before, _ in sample}


def verify_overlap(remote, contact):
    if remote.keys() != contact.keys():
        raise ValueError("moving the player changed the blast footprint")
    if any(remote[i][0] != contact[i][0] for i in remote):
        raise ValueError("the two positions do not share the same background")
    under = {i for i in remote if remote[i][1] != contact[i][1]}
    changed = {i for i in remote if remote[i][2] != contact[i][2]}
    if not changed or not changed <= under:
        raise ValueError("changed blast colors outside the player overlap or no overlap exercised")
    print(f"{len(remote):,} blast pixels at both positions. All {len(changed)} color changes "
          f"between positions fall on the {len(under)} pixels changed by the death sprite.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, default=display.ROOT / "build/native/bulanci.exe")
    parser.add_argument("--blast", action="store_true", help="compare contact and remote mine blasts")
    parser.add_argument("--output", type=Path, default=display.ROOT / "build/verify/weapons")
    args = parser.parse_args()
    sys.path.insert(0, str(display.ROOT / "scripts"))
    native = args.native.read_bytes()
    sites = display.addresses(native, args.native.with_suffix(".map"), True,
                              SITES | BLAST_SITES if args.blast else SITES)
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    if args.blast:
        results = {}
        for scenario, key in (("remote", 0xc8), ("contact", 0x39)):
            display.run_pair(native, sites, runtime, args.output / scenario, {
                "training": True, "weapons": True, "blast": True, "interval": 20,
                "presentInterval": 85, "frames": 216, "remote": scenario == "remote",
                "scanCodes": [0xc8, 0xcb, 0x39, 0x39, 0x39, key, 0x39, 0x39],
            })
            results[scenario] = verify_blast(args.output / scenario / "reference", scenario == "remote")
        verify_overlap(**results)
        return
    display.run_pair(native, sites, runtime, args.output, {
        "training": True, "weapons": True, "interval": 20, "presentInterval": 50, "frames": 336,
        # Move away from the lower edge, then fire in each direction.
        "scanCodes": [0xc8, 0xc8, 0xcb, 0x39, 0xc8, 0x39, 0xcd, 0x39,
                      0xd0, 0x39, 0xcb, 0x39, 0x39, 0x39, 0xc8],
    })
    verify_weapons(args.output / "reference")


if __name__ == "__main__":
    main()
