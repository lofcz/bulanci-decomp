"""Linked identities, local data order and both sides of the comparison."""

from pathlib import Path
from types import SimpleNamespace
import unittest

import check_linked
import check_matches
from eh.funcinfo import PEReader
import linked_data
import match_leaf as leaf


class LinkedTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        rows = check_matches.submissions()
        cls.rows = {va: rows[va] for va in (0x403490, 0x423d90, 0x425450)}
        objects = {}
        errors = check_matches.verify(cls.rows, objects=objects)
        if errors:
            raise AssertionError(errors)
        cls.raw = {Path(p).with_suffix(".obj").name: data for p, data in objects.items()}
        cls.pe = PEReader(leaf.reference_image())

    def setUp(self):
        self.bindings = {Path(r["source"]).with_suffix(".obj").name:
                         {r["symbol"]: va, **r["bindings"]} for va, r in self.rows.items()}

    def test_bad_target_and_missing_queue_destructor(self):
        def verify():
            return check_linked.compare(self.pe, self.rows, self.raw, self.bindings)
        self.assertEqual(verify(), dict(functions=3, bytes=24))
        mouse = self.bindings["CGunMouse.obj"]
        mouse["?Resize@?$CDSArray@UPoint@IDSImage@@@@QAEXH@Z"] += 4
        with self.assertRaisesRegex(ValueError, "differs from the linked image"):
            verify()
        mouse["??1CDSPointArray@@QAE@XZ"] = mouse.pop("??1CGunMouseCoordQueue@@QAE@XZ")
        with self.assertRaisesRegex(ValueError, "Missing linked"):
            verify()

    def test_icf_fold_of_adjustors_is_not_a_second_function(self):
        # Both jump stubs have the same object code. Folding their respective
        # deleting destructors makes their fully relocated bytes agree too.
        first, second = self.rows[0x403490], self.rows[0x423d90]
        ruch = self.bindings["CRuch.obj"]
        ruch[second["symbol"]] = 0x403490
        ruch[next(iter(second["bindings"]))] = next(iter(first["bindings"].values()))
        with self.assertRaisesRegex(ValueError, "Overlapping"):
            check_linked.compare(self.pe, self.rows, self.raw, self.bindings)

    def test_static_scope(self):
        public, scope = check_linked.symbol_tables({
            "_initial_setup": {("jdinput.obj", 100), ("jcmaster.obj", 200)}})
        self.assertNotIn("_initial_setup", public)
        self.assertEqual(scope["jdinput.obj"]["_initial_setup"], 100)
        with self.assertRaisesRegex(ValueError, "Ambiguous"):
            check_linked.symbol_tables({"_local": {("same.obj", 1), ("same.obj", 2)}})

    def test_private_codec_prefix_must_have_one_aligned_placement(self):
        head = SimpleNamespace(symbols=[], size=12, flags=0x400000)
        tail = SimpleNamespace(symbols=[SimpleNamespace(name="_natural_order", value=4)],
                               flags=0x400000)
        group = [("a", head), ("b", tail)]
        mapped = {"a": {}, "b": {"_natural_order": 0x114}}
        self.assertEqual(linked_data.archive_start(group, mapped), 0x100)
        head.flags = 0x300000
        with self.assertRaisesRegex(ValueError, "Ambiguous"):
            linked_data.archive_start(group, mapped)
        with self.assertRaisesRegex(ValueError, "No map anchor"):
            linked_data.archive_start(group, {"a": {}, "b": {}})
