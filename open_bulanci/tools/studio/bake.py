import argparse
from contextlib import nullcontext
from dataclasses import replace
import json
import os
from pathlib import Path
import shutil
import tempfile

import numpy as np

from equipment import collection
from materials import bake as bake_materials
import objectives
from rig import animate, animate_player, bind
import scenery
from shape import sculta
from sprites import CELL, ELEVATION, FOOT, TEXELS_PER_PIXEL, UNIT, VIEWS, actor_frame, atlas, camera, load, project
from texturing import Turnaround


HERE = Path(__file__).resolve().parent
INPUT = HERE / "input"
ART = HERE.parents[1] / "assets" / "studio"
DEFAULT_TOOL = HERE.parents[3] / "OpenHades2/references/sculta/target/release/sculta"
SPECIAL = ("sniper", "explosive", "smoke", "flash")
CLASSIC = ("pistol", "shotgun", "machine", "rocket", "mine", "detonator")
PAYLOAD = ("explosive", "smoke", "flash", "missile", "mine")
MOTION = {"idle": ("Idle", 0), "walk_a": ("Walk", 1), "walk_b": ("Walk", 3), "dash": ("Dash", 1)}
JUMP = {"rise": ("Jump", 1), "tuck": ("Jump", 2), "brace": ("Jump", 3)}
SOCKET = [0, 0.015, 0.045]
FLIGHT_SCALE = 218 * TEXELS_PER_PIXEL


def compile_meshes(tool, inputs, destination, work):
    destination.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(inputs / "cushion.glb", work / "cushion.glb")
    static = sculta(tool, work, (HERE / "pillow.sculta").read_text(), "Pillow", scene=True)
    actor = bind(static, Turnaround(inputs))
    animate_player(actor)
    actor.save(destination / "pillow.glb")
    objectives.compile_props(tool, destination, work)
    scenery.compile_props(tool, destination.parent / "props", work / "scenery")
    for name, item in collection().items():
        mesh = bind(item.compile(tool, work, name))
        clips = {
            "pistol": ("Slide", "translation", [0, 0, -0.07]),
            "shotgun": ("Pump", "translation", [0, 0, -0.084]),
            "mine": ("Button", "translation", [0, -0.015, 0]),
            "detonator": ("Button", "translation", [0, 0, -0.02]),
            "missile": ("Grip", "rotation", [0, 0, 175])
        }
        default = ("Ring", "rotation", [70, 0, 15]) if name in PAYLOAD else ("Grip", "rotation", [-11, 0, 0])
        joint, track, value = clips.get(name, default)
        animate(mesh, "Use", [{}, {joint: {track: value}}, {}], 0.08)
        mesh.save(destination / (name + ".glb"))


def draw_assets(directory):
    source = directory / "models"
    player = load(source / "pillow.glb")
    poses = [actor_frame(player, clip, key) for clip, key in MOTION.values()]
    jump = [actor_frame(player, clip, key) for clip, key in JUMP.values()]
    items = {name: actor_frame(load(source / f"{name}.glb")) for name in collection()}
    grip = poses[0].anchors["RightHand"] + SOCKET
    held = {name: replace(item, vertices=item.vertices + grip) for name, item in items.items()}
    for name in SPECIAL:
        carrier = actor_frame(player, "Aim" if name == "sniper" else "Throw", 1)
        poses.append(carrier.append(items[name], carrier.anchors["RightHand"] + SOCKET))
    payload = []
    for name in PAYLOAD:
        item = items[name]
        center = (item.vertices.max(axis=0) + item.vertices.min(axis=0)) / 2
        payload.append(replace(item, vertices=item.vertices - center))
    atlas(directory / "payload", payload, size=FLIGHT_SCALE, origin=[CELL // 2, CELL // 2])
    atlas(directory / "gear", [held[name] for name in SPECIAL])
    atlas(directory / "weapons", [held[name] for name in CLASSIC])
    atlas(directory / "actors", poses)
    atlas(directory / "jump", jump)
    objectives.draw_props(directory)
    write_layout(directory, poses[:len(MOTION)] + jump)


def write_layout(directory, poses):
    def sockets(joint):
        anchors = [pose.anchors[joint] + SOCKET for pose in poses]
        return [[project(hand, camera(i))[:2].round().astype(int).tolist() for i in range(VIEWS)]
                for hand in anchors]

    ring = project(np.array([0, objectives.POLE_HEIGHT, 0]), camera(0))
    manifest = {
        "cell": CELL, "feet": FOOT.tolist(), "elevation": ELEVATION,
        "views": ["east", "south_east", "south", "south_west", "west", "north_west", "north", "north_east"],
        "actors": [*MOTION, *SPECIAL], "jump": [*JUMP], "gear": SPECIAL, "weapons": CLASSIC, "payload": PAYLOAD,
        "actor_scale": UNIT, "payload_scale": FLIGHT_SCALE,
        "motions": [*MOTION, *JUMP],
        "right_hand": sockets("RightHand"), "left_hand": sockets("LeftHand"),
        "objectives": objectives.ROWS, "flag_socket": ring[:2].round(2).tolist()
    }
    (directory / "atlas.json").write_text(json.dumps(manifest, separators=(",", ":")) + "\n")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, default=ART)
    parser.add_argument("--inputs", type=Path, default=INPUT)
    parser.add_argument("--sculta", type=Path, default=os.environ.get("SCULTA", shutil.which("sculta") or DEFAULT_TOOL))
    parser.add_argument("--render-only", action="store_true")
    parser.add_argument("--work", type=Path)
    args = parser.parse_args()
    if not args.render_only:
        stage = nullcontext(args.work) if args.work else tempfile.TemporaryDirectory(prefix="bulanci-studio-")
        with stage as work:
            path = Path(work).resolve()
            path.mkdir(parents=True, exist_ok=True)
            compile_meshes(args.sculta.resolve(), args.inputs, args.out / "models", path)
    draw_assets(args.out)
    bake_materials(args.out)


if __name__ == "__main__":
    main()
