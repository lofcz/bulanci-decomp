import json
from pathlib import Path
from random import Random
from tempfile import TemporaryDirectory
import unittest

from builder import DROP_COUNT, TEAM_SIZE, UNIT
from community import (COVER_HEIGHT, THROUGH_HEIGHT, Community, discover, footprints,
                       identifier, partition, project_depth)
from retail import FRAME_HEIGHT, FRAME_WIDTH, SCALE_X, SCALE_Y, TILT


class CommunityImport(unittest.TestCase):
    def test_depth_order_does_not_invert_when_a_tall_sprite_crosses_a_short_one(self):
        def raised(y, h, z):
            tile = {"uv": [0, 0, 1, 1]}
            project_depth(tile, dict(x=0, y=y, depth=y + h), 300, h, z)
            rows = []
            for x, v, height, _, t in tile["vertices"][::2]:
                self.assertAlmostEqual((v - height*TILT) / SCALE_Y, y + t*h, places=3)
                rows.append((y + t*h, height))
            for (top, a), (bottom, b) in zip(rows, rows[1:]):
                if top <= 264 <= bottom:
                    return a + (b - a) * (264 - top) / (bottom - top)
            self.fail("overlap row was omitted")
        self.assertLess(raised(262, 50, 0.4), raised(88, 289, 0.46))

    def test_partition_preserves_overlapping_covers_and_shoot_through_lanes(self):
        random = Random(501)
        rectangles = []
        for _ in range(120):
            x, y = random.randrange(36), random.randrange(29)
            rectangles.append((x, y, x + random.randrange(1, 13), y + random.randrange(1, 13),
                               random.choice((COVER_HEIGHT, THROUGH_HEIGHT))))

        def raster(boxes, exclusive):
            result = {}
            for x, y, right, bottom, height in boxes:
                for j in range(y, bottom):
                    for i in range(x, right):
                        if exclusive:
                            self.assertNotIn((i, j), result)
                        result[i, j] = max(result.get((i, j), 0), height)
            return result

        self.assertEqual(raster(rectangles, False), raster(partition(rectangles), True))

    def test_clipping_stays_subcell_precise(self):
        rect = dict(x1=-1, y1=25, x2=7, y2=FRAME_HEIGHT + 45)
        data = dict(obstacles=[dict(bounds=rect, fire_through=True)], walls=[])
        self.assertEqual(list(footprints(data)),
                         [(0, round(25*SCALE_Y), round(7*SCALE_X), round(FRAME_HEIGHT*SCALE_Y), THROUGH_HEIGHT)])

    def test_directory_order_and_slug_collisions_are_stable(self):
        with TemporaryDirectory() as work:
            folder = Path(work)
            for path in ("Válka.eap", "valka.EAP", "other.txt"):
                (folder / path).touch()
            discovered = discover([folder, folder / "valka.EAP"])
            used = set()
            self.assertEqual([identifier(f, used) for f in discovered], ["eap_valka", "eap_valka_2"])

    def test_import_uses_engine_samples_and_keeps_source_projection(self):
        starts = [(x, y) for y in range(50, FRAME_HEIGHT - 50, 20)
                  for x in range(50, FRAME_WIDTH - 50, 25) if abs(x - 400) > 75]
        sprite = dict(name="oak", layer=1, x=343, y=191, depth=229)
        data = dict(title="Landing", frame=[FRAME_WIDTH, FRAME_HEIGHT],
                    walls=[dict(x1=372, x2=429, y1=208, y2=232)],
                    layers=[sprite, dict(sprite, layer=0), dict(sprite, layer=2)],
                    obstacles=[], spawns=starts)
        sheet = dict(width=1024, height=48, sprites=dict(oak=[2, 2, 110, 44]))
        with TemporaryDirectory() as work:
            folder = Path(work)
            (folder / "layout.json").write_text(json.dumps(data))
            (folder / "atlas.json").write_text(json.dumps(sheet))
            level = Community(0, "test_map", folder).source()
        allowed = {(round(x*SCALE_X), round(y*SCALE_Y), 0) for x, y in starts}
        teams = [p for team in level["spawns"] for p in team]
        self.assertEqual(len(set(teams)), 2 * TEAM_SIZE)
        self.assertTrue(set(teams) <= allowed)
        self.assertEqual(len(set(level["drops"])), DROP_COUNT)
        self.assertEqual(len(level["brushes"]), 1)
        self.assertEqual(level["brushes"][0], dict(shape="clip", solid=0, replace=True))
        self.assertNotEqual(level["solids"][0][0][0] % UNIT, 0)
        self.assertEqual([bool(v.get("roof")) for v in level["cutouts"]], [True, False, True])
        x, y, z = level["cutouts"][0]["origin"]
        self.assertAlmostEqual(x / SCALE_X, 398, places=3)
        self.assertAlmostEqual((y - z*TILT) / SCALE_Y, 235, places=3)


if __name__ == "__main__":
    unittest.main()
