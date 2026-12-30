import struct
import unittest

import numpy as np

from bake import ART
from castle import FORT
from scenery import CAPS, PROPS, SHINGLES, STEM, VERTEX, WINDOW


def unpack(name):
    data = (ART / "props" / (name + ".obms")).read_bytes()
    magic, count, n = struct.unpack_from("<4sII", data)
    if magic != b"OBMS" or len(data) != 12 + count * 40 + n * 4:
        raise ValueError(f"{name} has a malformed mesh header")
    vertices = np.frombuffer(data, dtype=VERTEX, offset=12, count=count)
    indices = np.frombuffer(data, dtype="<u4", offset=12 + count * 40)
    return vertices, indices.reshape(-1, 3)


class Scenery(unittest.TestCase):
    def test_packed_geometry(self):
        for name in PROPS | FORT:
            with self.subTest(name=name):
                vertices, triangles = unpack(name)
                self.assertLess(triangles.max(), len(vertices))
                p = vertices["pos"]
                n = vertices["normal"]
                self.assertTrue(np.isfinite(p).all())
                np.testing.assert_allclose(np.linalg.norm(n, axis=1), 1, atol=1e-6)
                a, b, c = p[triangles].transpose(1, 0, 2)
                cross = np.cross(b - a, c - a)
                direction = np.sum(cross * n[triangles].mean(axis=1), axis=1)
                self.assertTrue((direction > 0).all())
                surface = vertices["surface"]
                self.assertTrue(((surface <= STEM) | np.isin(surface, [SHINGLES, WINDOW])).all())
                self.assertFalse(np.ptp(surface[triangles], axis=1).any())
                uv = vertices["uv"]
                regular = uv[~np.isin(surface, [STEM, SHINGLES])]
                self.assertTrue(((regular >= 0) & (regular <= 1)).all())

    def test_mushroom_uvs_follow_curvature(self):
        names = ("mushroom", "mushroom_bell", "mushroom_button", "mushroom_stem")
        for name, material in zip(names, (*CAPS, STEM)):
            vertices, faces = unpack(name)
            surface = vertices["surface"]
            detail = faces[surface[faces[:, 0]] == material]
            self.assertGreater(len(detail), 100)
            extent = np.ptp(vertices["uv"][detail], axis=1)
            self.assertLess(extent.max(), 0.25)
            self.assertLess(len(faces), 800)

    def test_grounded_proportions(self):
        for name in ("pine", "mushroom", "spool", "banner", "pillow", "crate"):
            with self.subTest(name=name):
                v, _ = unpack(name)
                z = v["pos"][:, 2]
                self.assertAlmostEqual(z.min(), 0)
                self.assertAlmostEqual(z.max(), 1)
        for name in ("crate", "mattress", "dais"):
            vertices, _ = unpack(name)
            np.testing.assert_array_equal(np.ptp(vertices["pos"], axis=0), [1, 1, 1])
            self.assertEqual(vertices["pos"][:, 2].min(), 0)

    def test_cloth_tint_mask(self):
        for name in ("spool", "pillow", "banner", "stall", "pine", "berries", "tower", "crown", "pennant"):
            with self.subTest(name=name):
                vertices, triangles = unpack(name)
                flags = vertices["color"][:, 3]
                np.testing.assert_array_equal(np.unique(flags), [0, 255])
                self.assertFalse(np.ptp(flags[triangles], axis=1).any())

    def test_pine_needle_uvs_use_short_spans_across_the_seam(self):
        vertices, triangles = unpack("pine")
        self.assertLess(len(triangles), 800)
        self.assertLess(np.ptp(vertices["uv"][triangles], axis=1).max(), 0.3)

    def test_wall_trim_is_modular(self):
        for name in ("brick", "stone", "timber"):
            vertices, _ = unpack(name)
            p = vertices["pos"]
            self.assertLessEqual(np.abs(p[:, 0]).max(), 0.5)
            self.assertGreater(np.abs(p[:, 1]).max(), 0.5)
            self.assertGreater(p[:, 2].max(), 1)

    def test_flower_budget(self):
        _, triangles = unpack("flowers")
        self.assertLess(len(triangles), 80)

    def test_tower_has_eight_glowing_windows_and_clear_tile_seams(self):
        tower, faces = unpack("tower")
        for surface in (WINDOW, SHINGLES):
            selection = tower["surface"] == surface
            self.assertTrue(selection.any())
            triangles = faces[selection[faces[:, 0]]]
            if surface == WINDOW:
                x, y = tower["pos"][selection].T[:2]
                panes = np.rint(np.arctan2(y, x) * 4 / np.pi).astype(int) % 8
                self.assertEqual(len(np.unique(panes)), 8)
            else:
                sides = np.ptp(tower["pos"][triangles, 2], axis=1) > 0
                self.assertLess(np.ptp(tower["uv"][triangles[sides], 0], axis=1).max(), 0.1)
