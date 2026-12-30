import json
from pathlib import Path
import shutil
import tempfile
import unittest

import numpy as np
from PIL import Image

from bake import ART, INPUT, JUMP, MOTION, SOCKET
from geometry import read
from objectives import ROWS
from raster import render
from rig import world
from sprites import CELL, PASSES, actor_frame, bake, camera, load, project
from texturing import Turnaround


class Studio(unittest.TestCase):
    def test_registration_rejects_mismatched_depth_pass(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder)
            for name in ("turn.png", "parts.png"):
                shutil.copyfile(INPUT / name, path / name)
            Image.new("L", (512, 512)).save(path / "depth.png")
            with self.assertRaisesRegex(ValueError, "1024×1024"):
                Turnaround(path)

    def test_skin_hierarchy_and_uvs(self):
        for path in (ART / "models").glob("*.glb"):
            with self.subTest(path=path):
                glb = load(path)
                self.assertTrue(glb.animations)
                skin = glb.skins[0]
                frames, _ = world(glb)
                inverse = read(glb, skin.inverseBindMatrices).reshape(-1, 4, 4).transpose(0, 2, 1)
                for matrix in frames[skin.joints] @ inverse:
                    np.testing.assert_allclose(matrix, np.eye(4), atol=1e-6)
                for part in glb.meshes[0].primitives:
                    attr = part.attributes
                    position = read(glb, attr.POSITION)
                    uv = read(glb, attr.TEXCOORD_0)
                    weight = read(glb, attr.WEIGHTS_0)
                    ids = read(glb, attr.JOINTS_0)
                    self.assertLess(read(glb, part.indices).max(), len(position))
                    self.assertEqual(len(position), len(uv))
                    self.assertTrue(np.all((uv >= 0) & (uv <= 1)))
                    self.assertTrue(np.all(ids < len(skin.joints)))
                    self.assertTrue(np.all(weight >= 0))
                    self.assertTrue(np.all(ids[weight == 0] == 0))
                    np.testing.assert_allclose(weight.sum(axis=1), 1.0, atol=1e-6)

    def test_all_angles_are_in_bounds(self):
        layout = json.loads((ART / "atlas.json").read_text())
        for name in ("actors", "jump", "gear", "weapons", "payload", "objectives"):
            layers = [np.asarray(Image.open(ART / f"{name}{suffix}.png")) for suffix in PASSES]
            height = CELL * len(layout[name])
            width = CELL * len(layout["views"])
            for layer in layers:
                self.assertEqual(layer.shape, (height, width, 4))
                np.testing.assert_array_equal(layer[:, :, 3], layers[0][:, :, 3])
            cells = layers[0][:, :, 3].reshape(-1, CELL, 8, CELL)
            self.assertTrue(cells.max(axis=(1, 3)).all())
            self.assertFalse(cells[:, [0, -1]].any())
            self.assertFalse(cells[:, :, :, [0, -1]].any())
            active = layers[0][:, :, 3] > 0
            normals = layers[1][active, :3] / 127.5 - 1
            np.testing.assert_allclose(np.linalg.norm(normals, axis=1), 1, atol=0.007)
            np.testing.assert_array_equal(layers[2][:, :, 1:3], layers[3][:, :, :2])

    def test_flag_stays_fastened_when_waving(self):
        model = load(ART / "models/flag.glb")
        idle = actor_frame(model)
        cloth = idle.materials[:, 3] > 0.5
        x = idle.vertices[:, 0]
        hoist = cloth & np.isclose(x, x[cloth].min())
        fly = cloth & np.isclose(x, x[cloth].max())
        for frame in (1, 2):
            wave = actor_frame(model, "Wave", frame)
            np.testing.assert_allclose(wave.vertices[hoist, 1], idle.vertices[hoist, 1])
            self.assertLess(np.linalg.norm(wave.vertices[hoist][:, [0, 2]], axis=1).max(), 0.047)
            self.assertGreater(np.linalg.norm(wave.vertices[fly] - idle.vertices[fly], axis=1).min(), 0.05)

    def test_planted_timer_flashes_from_all_angles(self):
        sheet = np.asarray(Image.open(ART / "objectives.png"))
        cells = sheet.reshape(len(ROWS), CELL, -1, CELL, 4)
        r, g, b = np.moveaxis(cells[..., :3], -1, 0)
        red = ((r > 230) & (g < 65) & (b < 65)).sum(axis=(1, 3))
        for state in ("planted_dim", "dropped"):
            self.assertTrue((red[ROWS.index("planted")] > red[ROWS.index(state)] + 100).all())

    def test_flag_socket_tracks_the_pedestal_ring(self):
        layout = json.loads((ART / "atlas.json").read_text())
        model = load(ART / "models/pedestal.glb")
        parts = (read(model, p.attributes.POSITION) for p in model.meshes[0].primitives)
        points = max(parts, key=lambda p: p[:, 1].max())
        center = (points.min(axis=0) + points.max(axis=0)) / 2
        for heading in range(len(layout["views"])):
            anchor = project(center, camera(heading))
            np.testing.assert_allclose(anchor[:2], layout["flag_socket"], atol=0.005)

    def test_hand_sockets_track_the_rig(self):
        layout = json.loads((ART / "atlas.json").read_text())
        model = load(ART / "models/pillow.glb")
        for index, (clip, key) in enumerate((MOTION | JUMP).values()):
            pose = actor_frame(model, clip, key)
            for joint, name in (("RightHand", "right_hand"), ("LeftHand", "left_hand")):
                for heading, expected in enumerate(layout[name][index]):
                    actual = project(pose.anchors[joint] + SOCKET, camera(heading))
                    np.testing.assert_array_equal(actual[:2].round().astype(int), expected)

    def test_walk_render_matches_atlas(self):
        model = load(ART / "models/pillow.glb")
        pose = actor_frame(model, "Walk", 1)
        for suffix, actual in zip(PASSES, bake(pose, 2)):
            saved = np.asarray(Image.open(ART / f"actors{suffix}.png"))
            np.testing.assert_allclose(saved[CELL:2*CELL, 2*CELL:3*CELL], actual, atol=1)

    def test_jump_passes_follow_rig_and_tuck_clear_of_the_floor(self):
        model = load(ART / "models/pillow.glb")
        tracks = [np.asarray(Image.open(ART / f"jump{suffix}.png")) for suffix in PASSES]
        clearance = {}
        for row, (name, (clip, key)) in enumerate(JUMP.items()):
            pose = actor_frame(model, clip, key)
            clearance[name] = pose.vertices[:, 1].min()
            x, y = row + 1, row
            for layer, actual in zip(tracks, bake(pose, x)):
                expected = layer[y*CELL:(y+1)*CELL, x*CELL:(x+1)*CELL]
                np.testing.assert_allclose(actual, expected, atol=1)
        self.assertGreater(min(clearance.values()), 0)
        self.assertGreater(clearance["tuck"], max(clearance["rise"], clearance["brace"]))

    def test_profile_eye_is_visible_through_team_tint(self):
        body = np.asarray(Image.open(ART / "actors.png"))
        dye = np.asarray(Image.open(ART / "actors_depth.png"))[:, :, 1]
        for heading, cheek in ((0, -0.31), (4, 0.31)):
            eye = np.array([cheek, 0.51, 0.10])
            x, y = project(eye, camera(heading))[:2].round().astype(int)
            x += CELL * heading
            lid = np.s_[y - 3:y + 4, x - 4:x + 5]
            white = body[lid][..., :3].min(axis=2) > 130
            self.assertGreater((white & (dye[lid] < 92)).mean(), 0.1)

    def test_raster_clips_fields_and_keeps_nearest(self):
        points = np.array([[-1, -1, 0], [10, 0, 0], [0, 10, 0]])
        points = np.concatenate((points, points + [0, 0, 1]))
        triangles = np.array([[3, 4, 5], [0, 1, 2]])
        depth, output = render((4, 4), points, triangles, points[:, 2:])
        np.testing.assert_array_equal(depth, 1)
        np.testing.assert_array_equal(output, 1)


if __name__ == "__main__":
    unittest.main()
