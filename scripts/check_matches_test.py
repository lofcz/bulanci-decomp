"""Static source review remains separate from the byte comparison."""
import unittest

import source_index
from check_matches import review_body, review_source


class SourceSubsetTest(unittest.TestCase):
    def test_actor_subset_retains_header_owned_collision_helpers(self):
        actor = source_index.ROOT / "src/bulanci/CBulanek.cpp"
        selected = source_index.subset(actor, [0x404730, 0x418300])
        self.assertIn('#include "CBulanek.h"', selected)
        self.assertIn("CGaming::SpatialQuery(", selected)
        self.assertIn("previous.Overlaps(", selected)
        self.assertNotIn("CDSRect::Overlaps(", selected)


class ReviewTest(unittest.TestCase):
    def test_entire_source_is_checked_including_helpers_and_headers(self):
        for path in ("src/bulanci/CGame.cpp", "include/bulanci/CGame.h"):
            review_source(path, 'const char* description = "volatile __asm";')
            for code in ("void Helper() { __asm { nop } }", "volatile int forced;",
                         "#define READ(value) _ReadWriteBarrier()", "#pragma optimize"):
                with self.subTest(path=path, code=code), self.assertRaises(ValueError):
                    review_source(path, code)

    def test_image_whitelist_is_scoped_to_the_reviewed_definitions(self):
        path = "src/bulanci/CDSFlxFile.cpp"
        body = 'void CDSFlxFile::DecodeRleColor() { __asm { lodsb } }'
        review_source(path, body)
        with self.assertRaisesRegex(ValueError, "source review"):
            review_source(path, body + "\nvoid CDSFlxFile::Other() { __asm { lodsb } }")
        with self.assertRaisesRegex(ValueError, "source review"):
            review_source("src/bulanci/CDSImage.cpp", "void Extra() { __asm { nop } }")

    def test_x86_requires_an_entire_reviewed_image_function(self):
        unit = "src/bulanci/CDSFlxFile.cpp"
        body = "__asm { lodsb }"
        review_body(unit, 0x432740, 56, body)
        for source, va, size in ((unit, 0x432740, 55), (unit, 0x432741, 55),
                                 ("src/bulanci/CGame.cpp", 0x432740, 56),
                                 ("src/bulanci/CDSJpegImage.cpp", 0x479a90, 40)):
            with self.assertRaisesRegex(ValueError, "source review"):
                review_body(source, va, size, body)

    def test_reviewed_x86_cannot_hide_other_disallowed_constructs(self):
        for extra in ("_emit 0x90", "__emit 0x90", "volatile int x", "STUB_BODY()",
                      "__declspec(naked)", "#pragma optimize"):
            with self.assertRaisesRegex(ValueError, "source review"):
                review_body("src/bulanci/CDSFlxFile.cpp", 0x432740, 56,
                            "__asm { lodsb } " + extra)


if __name__ == "__main__":
    unittest.main()
