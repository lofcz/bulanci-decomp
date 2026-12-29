import unittest

import map_previews
from map_catalog import pack


def editor_map(guid):
    return dict(eligible=True, tag=pack.FORMAT_TAG_EDITOR, levels=[dict(key=100004, guid=guid)],
                graphics=[100001, 100002], music=[100003])


class MapPreviewsTest(unittest.TestCase):
    def test_limit_and_duplicate_guids_split_sessions(self):
        maps = {name: editor_map(guid) for name, guid in zip("abcde", "aabcd")}
        groups = list(map_previews.batches(maps, 2))
        self.assertEqual([[r["file"] for r in group] for group in groups], [["a"], ["b", "c"], ["d", "e"]])
        with self.assertRaisesRegex(ValueError, "positive"):
            list(map_previews.batches(maps, 0))

    def test_ineligible_or_ambiguous_pack_cannot_provide_a_frame(self):
        for changes in (dict(eligible=False), dict(levels=[]), dict(graphics=[]),
                        dict(music=[100003, 100005]), dict(tag=pack.FORMAT_TAG_OVERLAY)):
            with self.subTest(changes=changes), self.assertRaisesRegex(ValueError, "editor level"):
                list(map_previews.batches({"a": editor_map("a") | changes}, 1))

    def setUp(self):
        self.levels, = map_previews.batches({"a.eap": editor_map("guid")}, 1)
        stats = dict(file="a.eap", source="a.eap", key=100004, music=100003,
                     resources=[100004, 100001, 100002, 100002])
        self.rows = [dict(event="select", file="a.eap"), dict(event="world"),
                     dict(sha256="preface", gameplay=dict(stats, scene="loading")),
                     dict(sha256="playfield", gameplay=dict(stats, scene="arena")), dict(event="end")]

    def test_every_requested_image_must_belong_to_the_selected_file(self):
        map_previews.verify_previews(self.rows, self.levels)
        for changes in (dict(source="b.eap"), dict(key=100005), dict(scene="arena"),
                        dict(resources=[100004, 100001]), dict(music=0),
                        dict(resources=[100001, 100002, 100003, 100004])):
            with self.subTest(changes=changes), self.assertRaisesRegex(ValueError, "incorrect provider"):
                rows = self.rows.copy()
                rows[2] = dict(rows[2], gameplay=rows[2]["gameplay"] | changes)
                map_previews.verify_previews(rows, self.levels)

    def test_missing_teardown_or_repeated_frame_fails(self):
        with self.assertRaisesRegex(ValueError, "sequence"):
            map_previews.verify_previews(self.rows[:-1], self.levels)
        self.rows[3]["sha256"] = self.rows[2]["sha256"]
        with self.assertRaisesRegex(ValueError, "static"):
            map_previews.verify_previews(self.rows, self.levels)


if __name__ == "__main__":
    unittest.main()
