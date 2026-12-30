import unittest

import history_pages as history


class HistoryPagesTest(unittest.TestCase):
    def setUp(self):
        self.rows = []
        self.frames = {}
        for step, index in enumerate((0, 1, 2, 1, 2, 0)):
            frame = 30 * step
            movies = int(index > 0)
            self.rows.append(dict(event="page", frame=frame, index=index, exports=[[0, 1, 1]],
                                  labels=1, boxes=0, images=0, movies=movies, colors=1, children=1 + movies))
            pixels = bytearray(800 * 600 * 2)
            pixels[0] = step
            pixels[2 * (800 * 70 + 260)] = index + 1
            self.frames[frame + history.PAGE_SETTLE_FRAMES] = pixels

    def check(self):
        history.verify_pages(self.rows, self.frames.__getitem__)

    def test_only_page_contents_must_repeat(self):
        self.check()
        self.frames[max(self.frames)][2 * (800 * 70 + 260)] = 0
        with self.assertRaisesRegex(ValueError, "changed on revisit"):
            self.check()

    def test_different_scripts_must_change_visible_contents(self):
        blank = bytes(800 * 600 * 2)
        with self.assertRaisesRegex(ValueError, "identical content"):
            history.verify_pages(self.rows, lambda frame: blank)

    def test_missing_page_and_wrong_language_are_rejected(self):
        with self.assertRaisesRegex(ValueError, "navigation"):
            history.verify_pages(self.rows[1:], self.frames.__getitem__)
        self.rows[0]["exports"] = [[0, 1, 2]]
        with self.assertRaisesRegex(ValueError, "language"):
            self.check()

    def test_widgets_must_be_attached(self):
        self.rows[2]["children"] -= 1
        with self.assertRaisesRegex(ValueError, "widgets"):
            self.check()


if __name__ == "__main__":
    unittest.main()
