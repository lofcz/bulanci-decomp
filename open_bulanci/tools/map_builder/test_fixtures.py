import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from builder import MAPS
from fixtures import fixtures, LAYOUTS, preview


class AuthoredFixtures(unittest.TestCase):
    def test_authored_cover_is_independent_of_lamp_colors_positions_and_count(self):
        for file in sorted(LAYOUTS.glob("*.parts.json")):
            slug = file.name.removesuffix(".parts.json")
            with self.subTest(slug=slug):
                source = json.loads((MAPS / f"{slug}.json").read_text(encoding="utf-8"))
                expected = source["parts"]
                for part in expected:
                    part.pop("mass_grams")
                self.assertEqual(list(fixtures(slug)), expected)

    def test_new_layout_accepts_a_namespaced_mesh_and_an_untextured_support(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            profiles = {
                "beam": dict(material="Timber", size=[96, 32, 6]),
                "parcel": dict(material="Canvas", mesh="harbor/pouch", size=[17, 26, 19], health=37),
            }
            rows = [["beam", [32, 32, 12]], ["parcel", [34, 33, 18]]]
            (root / "profiles.json").write_text(json.dumps(profiles))
            (root / "harbor.parts.json").write_text(json.dumps(rows))
            shelf, package = fixtures("harbor", root)
            self.assertEqual(shelf["mesh"], "")
            self.assertEqual(shelf["max"][2], package["min"][2])
            self.assertEqual(package, dict(min=[34, 33, 18], max=[51, 59, 37], material="Canvas",
                                           tag="parcel", mesh="harbor/pouch", health=37))
            source = dict(slug="harbor")
            preview(source)
            self.assertEqual(source, dict(slug="harbor"))
