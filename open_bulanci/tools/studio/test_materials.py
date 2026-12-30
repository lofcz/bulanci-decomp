from pathlib import Path
import tempfile
import unittest

import numpy as np
from PIL import Image

import materials


class Materials(unittest.TestCase):
    def test_packed_surfaces(self):
        with tempfile.TemporaryDirectory() as folder:
            materials.bake(Path(folder))
            rgb = np.asarray(Image.open(Path(folder) / "materials.png"))
            normal = np.asarray(Image.open(Path(folder) / "materials_normals.png"))
        self.assertEqual(rgb.shape, (512, 1280, 3))
        self.assertEqual(normal.shape, rgb.shape)
        cells = rgb.reshape(2, 256, 5, 256, 3)
        self.assertTrue((cells.std(axis=(1, 3)) > 1).all())
        vectors = normal / 127.5 - 1
        self.assertTrue((vectors[..., 2] > 0).all())
        np.testing.assert_allclose(np.linalg.norm(vectors, axis=2), 1, atol=0.007)

    def test_slope_convention(self):
        height = materials.X + materials.Y
        vectors = materials.normal_map(height) / 127.5 - 1
        self.assertLess(vectors[1, 1, 0], 0)
        self.assertGreater(vectors[1, 1, 1], 0)
        self.assertGreater(vectors[0, 0, 0], 0)
        self.assertLess(vectors[0, 0, 1], 0)


if __name__ == "__main__":
    unittest.main()
