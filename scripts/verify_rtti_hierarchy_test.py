"""Verify VC8 base descriptor identity against a complete engine hierarchy."""

import unittest

import check_matches
from eh.pe_rtti import build_index
from eh.rtti import verify_hierarchy, verify_rtti


class BaseDescriptorTest(unittest.TestCase):
    def test_decorated_displacements_and_attributes(self):
        source = "src/bulanci/CDSBitmap.cpp"
        rows = {va: r for va, r in check_matches.submissions().items() if r["source"] == source}
        objects = {}
        self.assertEqual(check_matches.verify(rows, objects=objects), {})
        raw = objects[source]
        (anchor,) = [
            t for t in build_index()["vtables"].values()
            if t["name"] == ".?AVCDSBitmap@@" and t["offset"] == 104
        ]
        root = "??_R3CDSBitmap@@8"
        locator = "??_R4CDSBitmap@@6BIDSInterface@@@"
        graph = verify_hierarchy(raw, root, anchor["hierarchy"])
        self.assertEqual(verify_rtti(raw, locator, anchor["locator"])[1:], graph)
        names = {r["symbol"] for r in graph if r["kind"] == "BaseClassDescriptor"}
        # Change only a COFF symbol name. The section data, relocation sites,
        # referenced class, and all PE bytes remain unchanged.
        for field, name, part, replacement in (
            ("mdisp", "??_R13?0A@EA@ODSImage@@8", "3?", "7?"),
            ("mdisp", "??_R1GI@?0A@EA@IDSBitmap@@8", "GI@", "GM@"),
            ("pdisp", "??_R1A@?0A@EA@CDSView@@8", "?0", "?1"),
            ("vdisp", "??_R1A@?0A@EA@CDSObject@@8", "?0A@", "?0B@"),
            ("attributes", "??_R1A@?0A@EA@CDSBitmap@@8", "EA@", "EC@"),
        ):
            with self.subTest(field=field, symbol=name):
                self.assertIn(name, names)
                self.assertEqual(raw.count(name.encode()), 1)
                altered = raw.replace(name.encode(), name.replace(part, replacement).encode())
                with self.assertRaisesRegex(ValueError, "base descriptor"):
                    verify_hierarchy(altered, root, anchor["hierarchy"])
                with self.assertRaisesRegex(ValueError, "base descriptor"):
                    verify_rtti(altered, locator, anchor["locator"])


if __name__ == "__main__":
    unittest.main()
