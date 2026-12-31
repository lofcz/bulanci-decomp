import json
import unittest

import numpy as np

from meshes import MATERIALS, ROOT
from test_meshes import unpack


ART = ROOT / "content/meshes/rooftops"
SOURCE = ROOT / "tools/studio/meshes/rooftops"


class RooftopArt(unittest.TestCase):
    def test_sculpted_surfaces_keep_their_colors_winding_and_uvs(self):
        for path in SOURCE.glob("*.sculta"):
            with self.subTest(name=path.stem):
                vertices, triangles = unpack((ART / (path.stem + ".obms")).read_bytes())
                definitions = json.loads(path.with_suffix(".mesh.json").read_text())["materials"]
                mapped = np.zeros(len(vertices), dtype=bool)
                for name, material in definitions.items():
                    mask = vertices["surface"] == MATERIALS[material["surface"]]
                    mask &= (vertices["color"][:, :3] == material["color"]).all(axis=1)
                    self.assertTrue(mask.any(), name)
                    mapped |= mask
                self.assertTrue(mapped.all())
                self.assertFalse(np.ptp(vertices["surface"][triangles], axis=1).any())
                a, b, c = vertices["pos"][triangles].transpose(1, 0, 2)
                normals = vertices["normal"][triangles].mean(axis=1)
                self.assertTrue(((np.cross(b - a, c - a) * normals).sum(axis=1) > 0).all())
                a, b, c = vertices["uv"][triangles].transpose(1, 0, 2)
                area = np.linalg.det(np.stack([b - a, c - a], axis=-1))
                self.assertTrue((abs(area) > 1e-10).all())

    def test_embroidered_colors_and_cloth_share_the_same_wind_profile(self):
        vertices, _ = unpack((ART / "linen.obms").read_bytes())
        fabric = vertices[vertices["surface"] == MATERIALS["Breeze"]]
        weight = fabric["color"][:, 3]
        self.assertGreater(len(np.unique(fabric["color"][:, :3], axis=0)), 2)
        expected = np.clip((77 - fabric["pos"][:, 2]) / 57, 0, 1)
        np.testing.assert_allclose(weight / 255, expected, atol=0.5 / 255 + 1e-6)
        self.assertGreater(weight.max(), 245)
        self.assertEqual(weight.min(), 0)

    def test_washer_porthole_faces_the_positive_y_axis(self):
        vertices, _ = unpack((ART / "washer.obms").read_bytes())
        glass = vertices[vertices["surface"] == MATERIALS["Glass"]]
        self.assertGreater(glass["pos"][:, 1].min(), 0)
        normal = glass["normal"][glass["pos"][:, 1].argmax()]
        self.assertGreater(normal[1], 0.99)
