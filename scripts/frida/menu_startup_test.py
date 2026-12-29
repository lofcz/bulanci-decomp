"""Regression checks for the menu replay's full RGB frame comparison."""

import unittest

from menu_startup import compare_frame


class MenuFrameTest(unittest.TestCase):
    frame = bytes(800 * 600 * 3)

    def test_animated_pixels_are_checked(self):
        # Cursor, scrolling text, player portrait, film scratch, and last pixel.
        for x, y in [(750, 540), (153, 425), (291, 139), (671, 0), (799, 599)]:
            with self.subTest(x=x, y=y):
                actual = bytearray(self.frame)
                offset = 3 * (800 * y + x)
                actual[offset:offset + 3] = b"RGB"
                with self.assertRaisesRegex(AssertionError, rf"\({x}, {y}\), 1 differed"):
                    compare_frame("lobby", self.frame, actual)

    def test_incomplete_frames_do_not_match(self):
        short = self.frame[:-3]
        with self.assertRaisesRegex(AssertionError, "incomplete"):
            compare_frame("menu", short, short)


if __name__ == "__main__":
    unittest.main()
