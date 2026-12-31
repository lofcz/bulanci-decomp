from collections import Counter
import unittest

from builder import Arena
from retail import SCALE_X, SCALE_Y, TILT, bedtime_story, dj_slaughter, eight_bit, exitus, malaria


class ProjectedScenery(unittest.TestCase):
    def test_scenery_owners_are_exclusive_even_on_a_wall_group(self):
        source = dj_slaughter().source()
        stage = next(p for p in source["cutouts"] if p.get("solids"))
        self.assertNotIn("props", source)
        stage["part"] = 0
        with self.assertRaisesRegex(AssertionError, "conflicting owners"):
            Arena.bake(source)
        del stage["part"]
        source["scenery"].append(dict(mesh="crate", light=0, solid=0))
        with self.assertRaisesRegex(AssertionError, "conflicting owners"):
            Arena.bake(source)

    def test_stage_faces_close_at_the_floor_even_when_rotated(self):
        stage = next(p for p in dj_slaughter().cutouts if p.get("solids"))
        points, indices = stage["vertices"], stage["indices"]
        edges = Counter()
        floor = {(x, y) for x, y, z, _, _ in points if not z}
        for x, y, z, _, _ in points:
            if z and abs(y - TILT * z) < 0.001:
                self.assertIn((x, y), floor)
        for i in range(0, len(indices), 3):
            a, b, c = (tuple(points[k][:3]) for k in indices[i:i + 3])
            self.assertEqual(len({a, b, c}), 3)
            for edge in ((a, b), (b, c), (c, a)):
                edges[tuple(sorted(edge))] += 1
        for (a, b), count in edges.items():
            if a[2] > 0 or b[2] > 0:
                self.assertEqual(count, 2, (a, b))

    def test_plank_bindings_touch_their_posts_on_both_ramps(self):
        for level in (bedtime_story(), malaria()):
            blocks = [b for b in level.brushes if b["shape"] == "block"]
            slopes = set()
            for post, strip in zip(blocks[::2], blocks[1::2], strict=True):
                self.assertEqual(post["solid"], strip["solid"])
                slopes.add(level.solids[post["solid"]][2])
                self.assertLessEqual(strip["lo"][2], post["hi"][2])
                self.assertGreater(strip["hi"][2], post["hi"][2])
            self.assertEqual(slopes, {"East", "Flat", "West"})

    def test_wireframe_vertices_follow_the_original_projected_pixels(self):
        grid = eight_bit()
        for item in grid.cutouts:
            if "solid" not in item:
                continue
            left, _, _, bottom = item["uv"]
            x0, y0, z0 = item["origin"]
            for x, y, z, u, v in item["vertices"]:
                x_rel = x - x0 + item["size"][0] / 2
                y_rel = y0 - y + TILT * (z - z0)
                self.assertAlmostEqual(x_rel, (u - left) * grid.sheet["width"] * SCALE_X, places=3)
                self.assertAlmostEqual(y_rel, (bottom - v) * grid.sheet["height"] * SCALE_Y, places=3)

    def test_painted_terrain_is_continuous_at_its_perimeter(self):
        for yard in (exitus(), malaria()):
            with self.subTest(level=yard.slug):
                self.check_perimeter(yard)

    def check_perimeter(self, yard):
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
