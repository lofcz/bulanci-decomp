"""Rebuild one multi-entry VC8 startup contribution and reject broken slots."""

from dataclasses import replace
import unittest

import check_matches
import check_startup
from eh.coff import parse


class StartupTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        source = "src/bulanci/CScrollBar.cpp"
        rows = {va: r for va, r in check_matches.submissions().items() if r["source"] == source}
        objects = {}
        errors = check_matches.verify(rows, jobs=1, objects=objects)
        if errors:
            raise AssertionError(errors)
        cls.raw = objects[source]
        cls.symbols = {r["symbol"]: va for va, r in rows.items() if r["symbol"].startswith("??__E")}

    def test_contribution(self):
        data = check_startup.initializers(parse(self.raw), self.symbols)
        entries = list(check_startup.expected_table(False))
        slots = [i for i, (name, _) in enumerate(entries) if name == "CScrollBar.obj"]
        self.assertEqual(slots, [slots[0], slots[0] + 1])
        pe = check_startup.PEReader(check_startup.leaf.reference_image())
        self.assertEqual(data, pe(0x47f218 + 4 * slots[0], 8))

    def test_independent_local_targets_and_complete_slots(self):
        for field in ("duplicate", "hole", "kind", "addend", "missing"):
            obj = parse(self.raw)
            sec, = [s for s in obj.sections.values() if s.name == ".CRT$XCU"]
            first, last = sec.relocations
            if field == "missing":
                sec.relocations.pop()
            else:
                sec.relocations[1] = {
                    "duplicate": replace(first, offset=last.offset),
                    "hole": replace(last, offset=0),
                    "kind": replace(last, type=20),
                    "addend": replace(last, addend=4),
                }[field]
            with self.subTest(field=field), self.assertRaises(ValueError):
                check_startup.initializers(obj, self.symbols)


if __name__ == "__main__":
    unittest.main()
