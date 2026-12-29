"""Verify VC8 base descriptor identity against a complete engine hierarchy."""

import unittest

import check_matches
from eh.pe_rtti import build_index
from eh.rtti import verify_hierarchy, verify_rtti


class HierarchyTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        sources = {f"src/bulanci/{name}.cpp" for name in ("CDSBitmap", "CAnim", "CMina")}
        rows = {va: r for va, r in check_matches.submissions().items() if r["source"] in sources}
        cls.objects = {}
        errors = check_matches.verify(rows, objects=cls.objects)
        if errors:
            raise AssertionError(errors)
        cls.tables = {
            (t["name"], t["offset"]): t for t in build_index()["vtables"].values()
        }

    def test_decorated_displacements_and_attributes(self):
        raw = self.objects["src/bulanci/CDSBitmap.cpp"]
        anchor = self.tables[".?AVCDSBitmap@@", 104]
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

    def test_inherited_locator_suffixes(self):
        # CAnim has one unnamed vfptr. In CMina it collides with the unnamed
        # vfptr of IDSUpdated, so VC8 qualifies both through their direct bases.
        raw = self.objects["src/bulanci/CAnim.cpp"]
        verify_rtti(raw, "??_R4CAnim@@6B@", self.tables[".?AVCAnim@@", 152]["locator"])
        for owner, offset, good, wrong in (
            ("CDSBitmap", 0, "CDSObject@@@", "CDSView@@@"),
            ("CDSBitmap", 4, "IDSStreamable@@@", "CDSChained@@@"),
            ("CDSBitmap", 104, "IDSInterface@@@", "IDSBitmap@@@"),
            ("CMina", 152, "CAnim@@@", "@"),
            ("CMina", 240, "IDSUpdated@@@", "@"),
        ):
            with self.subTest(owner=owner, offset=offset):
                raw = self.objects[f"src/bulanci/{owner}.cpp"]
                va = self.tables[f".?AV{owner}@@", offset]["locator"]
                stem = f"{owner}@@6B"
                verify_rtti(raw, "??_R4" + stem + good, va)
                # The table and locator still refer to the same COFF identity.
                for prefix in ("??_7", "??_R4"):
                    old = (prefix + stem + good).encode()
                    new = (prefix + stem + wrong).encode()
                    self.assertIn(old, raw)
                    raw = raw.replace(old, new.ljust(len(old), b"\0"))
                with self.assertRaisesRegex(ValueError, "locator suffix"):
                    verify_rtti(raw, "??_R4" + stem + wrong, va)


if __name__ == "__main__":
    unittest.main()
