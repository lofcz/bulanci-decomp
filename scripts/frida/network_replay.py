"""Replay peer messages offline in the lobby and arena of both game builds.

Run python scripts/frida/network_replay.py after scripts/build_game.py.
The host runs locally. No socket, DirectPlay session or external peer is needed.
"""

import argparse
import os
from pathlib import Path
import struct

import display_loop as display


SITES = {
    "bindings": 0x413620, "receivePacket": 0x415290, "transmit": 0x43B6D0,
    "joinTcp": 0x43B360, "remoteInput": 0x4209F0, "remoteFire": 0x420A70,
    "remoteReload": 0x4180C0, "placePickup": 0x41D280,
    "remotePickup": 0x41F010, "remoteSpecial": 0x41F030, "remoteHit": 0x417E80,
    "remoteRespawn": 0x420510,
    "beginBuffer": 0x412520, "finishBuffer": 0x415F80, "gameTimer": 0x416030,
    "initQueue": 0x430D60, "receive": 0x43AB70,
}


def verify_pause_buffer(rows):
    states = [row for row in rows if row.get("event") == "pauseBuffer"]
    expected = ["before-beginBuffer", "after-beginBuffer", "receive", "receive", "receive",
                "before-finishBuffer", "after-finishBuffer"]
    if [row["phase"] for row in states] != expected:
        raise ValueError("incomplete pause buffer trace")
    messages = [bytes(row["data"]) for row in states if row["phase"] == "receive"]
    if [len(data) for data in messages] != [7, 3, 3] or [data[0] for data in messages] != [13, 18, 10]:
        raise ValueError("missing movement, round time or resume message during pause")
    if messages[2][2] or int.from_bytes(messages[1][1:], "little") == states[0]["seconds"]:
        raise ValueError("expected a changed round time followed by resume")
    queued = bytearray()
    for row in states:
        if row["phase"] == "receive" and row["data"][0] != 10:
            data = bytes(row["data"])
            queued.extend(struct.pack("<II", 2, len(data)))
            queued.extend(data)
        if row["phase"] == "after-finishBuffer":
            queued.clear()
        if bytes(row["contents"]) != queued or row["position"] != len(queued):
            raise ValueError(f"unexpected pause buffer at {row['phase']}")
        if (row["remoteInput"], row["seconds"]) != (states[0]["remoteInput"], states[0]["seconds"]):
            raise ValueError("paused movement or round time was applied")


def verify_packets(rows, directory):
    """Require actual simulation and visible UI changes in addition to parity."""
    verify_pause_buffer(rows)
    events = [row for row in rows if row.get("event") == "packet"]
    for phase, expected in ((2, {0, 1}), (3, set(range(2, 26)) | {100}),
                            (6, set(range(10, 26)) - {11, 21})):
        seen = {e["code"] for e in events if e["phase"] == phase and e["sender"]}
        if expected - seen:
            raise ValueError(f"missing phase {phase} commands {sorted(expected - seen)}")
    rosters = [row for row in rows if row.get("event") == "roster"]
    if [r["keys"] for r in rosters] != [[0, 1], [0, 2], [1, 2]] or not rosters[-1]["levels"]:
        raise ValueError(f"missing full, incompatible or accepted join response {rosters}")
    frames = [row for row in rows if "gameplay" in row]
    stats = frames[-1]["gameplay"]
    if not all(stats[name] for name in ("remoteInput", "remoteFire", "remoteReload", "placePickup",
                                       "remotePickup", "remoteSpecial", "remoteHit", "remoteRespawn",
                                       "player", "primary", "bullet")):
        raise ValueError(f"network events did not reach gameplay {stats}")
    if len({tuple(f["gameplay"]["bounds"]) for f in frames if f["gameplay"]["player"]}) < 2:
        raise ValueError("the visible remote player never moved")

    last = {row["gameplay"]["stage"]: row for row in frames}

    def region(row, x, y, width, height):
        frame = (directory / display.frame_name(row)).read_bytes()
        start = 2 * (y * 800 + x)
        return b"".join(frame[i:i + 2 * width] for i in range(start, start + height * 1600, 1600))

    for before, after, box in (
            ("setup", "peer", (380, 185, 106, 28)),    # remote player's name
            ("peer", "settings", (355, 251, 150, 33)),  # time limit
            ("settings", "chat", (480, 320, 235, 32)),  # chat transcript
            ("game", "paused", (250, 255, 300, 90)),    # pause dialog
            ("paused", "resumed", (250, 255, 300, 90)),
            ("resumed", "hit", (420, 255, 80, 80)),
            ("hit", "respawned", (490, 340, 70, 65))):
        if region(last[before], *box) == region(last[after], *box):
            raise ValueError(f"no visible change from {before} to {after} at {box}")
    if last["hit"]["gameplay"]["remoteHit"] <= last["resumed"]["gameplay"]["remoteHit"]:
        raise ValueError("the hit packet did not reach collision resolution")
    for index, collected, point in ((1, "remoteSpecial", (260, 320)), (2, "remotePickup", (540, 380))):
        before = [f for f in frames if f["gameplay"]["placePickup"] < index]
        visible = [f for f in frames if f["gameplay"]["placePickup"] == index
                   and not f["gameplay"][collected]]
        after = [f for f in frames if f["gameplay"][collected]]
        if not before or not visible or not after:
            raise ValueError(f"incomplete pickup sequence at {point}")
        placed = region(visible[-1], *point, 50, 50)
        if placed in (region(before[-1], *point, 50, 50), region(after[0], *point, 50, 50)):
            raise ValueError(f"pickup did not appear and disappear at {point}")
    print(f"Compared {len(events)} offline packets, lobby settings, chat, pause and respawn.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    args = display.parse_build_args(parser, "network")
    native = args.native.read_bytes()
    sites = display.addresses(native, args.native.with_suffix(".map"), True, SITES)
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    display.run_pair(native, sites, runtime, args.output, {
        "training": True, "network": True, "interval": 16, "frames": 208,
    })


if __name__ == "__main__":
    main()
