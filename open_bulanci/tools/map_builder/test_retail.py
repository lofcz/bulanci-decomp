from collections import Counter
import unittest

from retail import SCALE_X, SCALE_Y, TILT, exitus


class ProjectedScenery(unittest.TestCase):
    def test_painted_terrain_is_continuous_at_its_perimeter(self):
        yard = exitus()
        reliefs = [patch for patch in yard.cutouts if "vertices" in patch and not patch.get("cast_shadow", True)]
        self.assertTrue(reliefs)
        for patch in reliefs:
            points, indices = patch["vertices"], patch["indices"]
            self.assertEqual(set(indices), set(range(len(points))))
            edges = Counter()
            for a, b, c in zip(indices[::3], indices[1::3], indices[2::3]):
                self.assertGreater(max(points[k][2] for k in (a, b, c)), 0)
                for edge in ((a, b), (b, c), (c, a)):
                    edges[tuple(sorted(edge))] += 1
            for (a, b), count in edges.items():
                if count == 1:
                    self.assertEqual((points[a][2], points[b][2]), (0, 0))
            left, _, _, bottom = patch["uv"]
            offset = patch["origin"][0] - patch["size"][0] / 2
            for x, y, z, u, v in points:
                self.assertAlmostEqual(x - offset, (u - left) * yard.sheet["width"] * SCALE_X, places=3)
                expected = patch["origin"][1] - (bottom - v) * yard.sheet["height"] * SCALE_Y
                self.assertAlmostEqual(y - TILT * z, expected, places=3)

    def test_grave_markers_have_one_silhouette_per_breakable(self):
        markers = [item["part"] for item in exitus().cutouts if "part" in item]
        self.assertTrue(markers)
        self.assertEqual(len(markers), len(set(markers)))
