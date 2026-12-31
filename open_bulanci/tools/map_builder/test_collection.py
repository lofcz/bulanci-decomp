import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from collection import compare_maps, copy_volume, group_files, scenes_for, volumes
from community import Community, discover
from retail import FRAME_HEIGHT, FRAME_WIDTH, SCALE_X, SCALE_Y, TILT


class CommunityCollections(unittest.TestCase):
    def test_repack_keeps_originals_and_only_inherits_unchanged_materials(self):
        defaults = [dict(material="Timber", density=620), dict(material="Glass", density=2300)]
        changes = dict(defaults[1], density=2180)
        data = dict(id=0, slug="pier", name="Pier", solids=[], spawns=[[], []], drops=[],
                    interactions=dict(mines=[[4, 8, 0]]))
        with TemporaryDirectory() as work:
            folder = Path(work)
            source, copy = folder / "old", folder / "new"
            (source / "maps/pier").mkdir(parents=True)
            image = source / "maps/pier/art.png"
            image.write_bytes(b"boardwalk")
            maps = [dict(data, surfaces=defaults),
                    dict(data, slug="dock", id=1, surfaces=[defaults[0], changes]),
                    dict(data, slug="wharf", id=2)]
            for level in maps:
                (source / "maps" / f'{level["slug"]}.json').write_text(json.dumps(level))
            entries = copy_volume(source, copy, defaults)
            self.assertEqual(len(entries), len(maps))
            self.assertEqual(entries["dock"]["mines"], 1)
            self.assertEqual(json.loads((copy / "maps/pier.json").read_bytes()), data)
            self.assertEqual(json.loads((copy / "maps/dock.json").read_bytes())["surfaces"], [changes])
            self.assertEqual((copy / "maps/wharf.json").read_bytes(), (source / "maps/wharf.json").read_bytes())
            self.assertEqual(json.loads((source / "maps/pier.json").read_bytes()), maps[0])
            cloned = copy / "maps/pier/art.png"
            self.assertEqual(cloned.read_bytes(), image.read_bytes())
            cloned.write_bytes(b"paint")
            self.assertEqual(image.read_bytes(), b"boardwalk")

    def test_exact_duplicates_share_sources_but_matching_art_keeps_distinct_maps(self):
        with TemporaryDirectory() as work:
            folder = Path(work)
            for filename, payload in (("towers.eap", b"A"), ("walls.eap", b"A"), ("walls2.eap", b"B")):
                (folder / filename).write_bytes(payload)
            groups = group_files([folder])
            self.assertEqual(len(groups), 2)
            stages = []
            for key in range(2):
                stage = folder / str(key)
                stage.mkdir()
                (stage / "layout.json").write_text(json.dumps(dict(key=key, layers=[], title="Walls")))
                (stage / "ground.png").write_bytes(b"floor")
                stages.append(stage)
            first, second = scenes_for(groups, stages)
            self.assertEqual(first.files, ["towers.eap", "walls.eap"])
            self.assertEqual(second.same_scene_as, first.slug)
            self.assertNotEqual(second.slug, first.slug)
            (stages[-1] / "ground.png").write_bytes(b"grass")
            self.assertIsNone(list(scenes_for(groups, stages))[1].same_scene_as)
            with patch("collection.MAX_VOLUME_ART", 9):
                self.assertEqual(list(volumes([first, second], 10)), [[first], [second]])
            self.assertEqual(list(volumes([first, second], 1)), [[first], [second]])

    def test_collection_spans_the_single_pack_id_limit(self):
        with TemporaryDirectory() as work:
            folder = Path(work)
            for i in range(260):
                (folder / f"{i}.eap").touch()
            with self.assertRaisesRegex(ValueError, "at most 255"):
                discover([folder])
            self.assertEqual(len(discover([folder], limit=None)), 260)

    def test_round_trip_checks_the_texture_contents_and_map_inventory(self):
        with TemporaryDirectory() as work:
            first, second = (Path(work) / name for name in ("in", "out"))
            for base in (first, second):
                (base / "maps/yard").mkdir(parents=True)
                (base / "maps/yard.json").write_text("{}")
                (base / "maps/yard/ground.png").write_bytes(b"stone")
            compare_maps(first, second)
            (second / "maps/yard/ground.png").write_bytes(b"glass")
            with self.assertRaisesRegex(ValueError, "ground.png"):
                compare_maps(first, second)
            (second / "maps/yard/ground.png").write_bytes(b"stone")
            (second / "maps/unrelated.json").write_text("{}")
            with self.assertRaisesRegex(ValueError, "unrelated.json"):
                compare_maps(first, second)

    def test_disconnected_rooms_scale_uniformly_without_removing_walls(self):
        starts = [(x, y) for x in range(35, 136, 8) for y in range(29, 100, 8)]
        sprite = dict(name="gate", layer=1, x=30, y=54, depth=94)
        walls = [dict(x1=170, x2=FRAME_WIDTH, y1=0, y2=FRAME_HEIGHT),
                 dict(x1=0, x2=170, y1=124, y2=FRAME_HEIGHT)]
        data = dict(title="Room", frame=[FRAME_WIDTH, FRAME_HEIGHT],
                    walls=walls, layers=[sprite], obstacles=[], spawns=starts)
        sheet = dict(width=1024, height=48, sprites=dict(gate=[2, 2, 110, 44]))
        with TemporaryDirectory() as work:
            folder = Path(work)
            (folder / "layout.json").write_text(json.dumps(data))
            (folder / "atlas.json").write_text(json.dumps(sheet))
            room = Community(0, "room", folder)
            source = room.source()
        scale = room.scale
        self.assertGreater(scale, 1)
        self.assertEqual(len(source["drops"]), 100)
        self.assertEqual(source["solids"][0][0][0], round(170 * SCALE_X * scale))
        self.assertAlmostEqual(source["preview"]["zoom"] * source["width"], FRAME_WIDTH)
        x, y, z = source["cutouts"][0]["origin"]
        self.assertAlmostEqual(x / (SCALE_X * scale), 85, places=3)
        self.assertAlmostEqual((y - z*TILT) / (SCALE_Y * scale), 98, places=3)
        allowed = {(round(x*SCALE_X*scale), round(y*SCALE_Y*scale), 0) for x, y in starts}
        self.assertTrue(all(set(team) <= allowed for team in source["spawns"]))


if __name__ == "__main__":
    unittest.main()
