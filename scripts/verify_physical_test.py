"""Run with python scripts/verify_physical_test.py."""
from types import SimpleNamespace
import unittest

from verify_physical import EXECUTE, image_hints, partition, spans


class PhysicalTest(unittest.TestCase):
    def setUp(self):
        self.pe = SimpleNamespace(sections=[(10, 20, 0, EXECUTE), (20, 25, 10, 0),
                                           (30, 34, 15, EXECUTE)],
                                  read=lambda start, size, code: b"\xcc" * size)

    def test_only_executable_bytes(self):
        proofs = {"units": [{"va": "0xc", "size": 3}],
                  "sdk": [{"va": 15, "size": 5}, {"va": 20, "size": 4}]}
        covered, gaps = partition(self.pe, proofs)
        self.assertEqual(covered, {"units": 3, "sdk": 5})
        self.assertEqual(gaps, [(10, 12), (30, 34)])
        hints = {10: "catch", 14: "covered", 31: "review", 34: "end"}
        self.assertEqual(list(spans(self.pe, gaps, hints)),
                         [(10, 12, "catch"), (30, 31, "CC bytes"), (31, 34, "review")])

    def test_unmatched_bodies_never_bridge_or_extend_verified_regions(self):
        gaps = [(10, 17), (18, 20)]
        hints = {13: "catch target", 16: "partial"}
        bodies = {11: (15, "Image", "read"), 16: (20, "Image", "write")}
        image_hints(gaps, hints, bodies)
        self.assertEqual(list(spans(self.pe, gaps, hints)), [
            (10, 11, "CC bytes"), (11, 15, "open Image.cpp read"),
            (15, 16, "CC bytes"), (16, 17, "partial"), (18, 20, "CC bytes")])

    def test_reject_bad_placement(self):
        for start, size in [(9, 1), (12, 0), (19, 2), (25, 2), (33, 2), (11, 3)]:
            with self.subTest(start=start), self.assertRaises(ValueError):
                partition(self.pe, {"units": [{"va": 10, "size": 2}],
                                    "eh": [{"va": start, "size": size}]})


if __name__ == "__main__":
    unittest.main()
