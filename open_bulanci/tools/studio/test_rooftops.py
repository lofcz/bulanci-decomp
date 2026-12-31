import unittest

import numpy as np

from meshes import MATERIALS, ROOT
from test_meshes import unpack


ART = ROOT / "content/meshes/rooftops"


class RooftopArt(unittest.TestCase):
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
