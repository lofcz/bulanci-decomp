"""Run with PYTHONPATH=scripts python -m unittest eh.funclets_test."""

import struct
import unittest

import check_matches
from eh.coff import parse
from eh.funclets import candidates
from eh.runtime import verified_bindings


GAMING = "src/bulanci/CGaming.cpp"
LOBBY = "src/bulanci/CStartGame2.cpp"
MODAL = "?RunPreMatchModal@CGaming@@QAEXXZ"
CTOR = "??0CStartGame2@@QAE@PAVCGame@@@Z"
LOCAL = (GAMING, MODAL, 0x41C290, 0x4773FB)
EXTERNAL = (LOBBY, CTOR, 0x4104F0, 0x4762C5)


class FuncletTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        sources = {GAMING, LOBBY, "src/bulanci/CGame.cpp", "src/bulanci/CControls.cpp"}
        rows = {k: r for k, r in check_matches.submissions().items() if r["source"] in sources}
        cls.objects = {}
        errors = check_matches.verify(rows, jobs=1, objects=cls.objects)
        if errors:
            raise AssertionError(errors)
        # Withhold both primaries even after the corresponding source matches.
        # Keep their checked callers, first callees and one sibling in the lobby TU.
        cls.rows = {k: rows[k] for k in (0x405560, 0x40FC20, 0x412520, 0x414790, 0x41D5F0)}
        cls.trusted = verified_bindings() | {r["symbol"]: k for k, r in cls.rows.items()}
        cls.coff = parse(cls.objects[GAMING])

    def check(self, *, rows=None, objects=None, trusted=None):
        return set(candidates(
            self.rows if rows is None else rows,
            self.objects if objects is None else objects,
            self.trusted if trusted is None else trusted,
        ))

    def corrupt(self, name, offset):
        obj = bytearray(self.objects[GAMING])
        sec = self.coff.symbol(name).section
        ptr, = struct.unpack_from("<I", obj, 20 + 40 * (sec - 1) + 20)
        obj[ptr + offset] ^= 1
        return self.objects | {GAMING: bytes(obj)}

    def test_incoming_calls_in_same_and_different_objects(self):
        self.assertEqual(self.check(objects=self.objects.__getitem__), {LOCAL, EXTERNAL})
        # Once the primary is already approved, only normal owner replay applies.
        self.assertEqual(self.check(trusted=self.trusted | {MODAL: LOCAL[2]}), {EXTERNAL})

    def test_caller_must_replay_and_reference_the_symbol(self):
        caller = self.rows[0x41D5F0]
        self.assertEqual(self.check(objects=self.corrupt(caller["symbol"], 0)), {EXTERNAL})
        # An unused binding leaves the otherwise exact caller's bytes unchanged.
        rows = dict(self.rows)
        del rows[0x414790]
        rows[0x41D5F0] = dict(caller, bindings=caller["bindings"] | {CTOR: EXTERNAL[2]})
        self.assertEqual(self.check(rows=rows), {LOCAL})

    def test_first_call_and_cookie_require_independent_bindings(self):
        trusted = dict(self.trusted)
        del trusted[self.rows[0x412520]["symbol"]]
        self.assertEqual(self.check(trusted=trusted), {EXTERNAL})
        trusted = dict(self.trusted)
        trusted["___security_cookie"] += 1
        self.assertFalse(self.check(trusted=trusted))

    def test_prologue_through_first_external_call(self):
        primary = self.coff.sections[self.coff.symbol(MODAL).section]
        call = next(r for r in primary.relocations if r.type == 20)
        for offset in (0, primary.relocations[0].offset, call.offset - 1, call.offset + 3):
            with self.subTest(offset=offset):
                self.assertEqual(self.check(objects=self.corrupt(MODAL, offset)), {EXTERNAL})

    def test_unwind_label_must_agree_with_registered_handler(self):
        obj = bytearray(self.objects[GAMING])
        table, = struct.unpack_from("<I", obj, 8)
        action, = [s for s in self.coff.symbols.values()
                   if s.name.startswith("__unwindfunclet$" + MODAL + "$")]
        struct.pack_into("<I", obj, table + 18 * action.index + 8, action.value + 1)
        self.assertEqual(self.check(objects=self.objects | {GAMING: bytes(obj)}), {EXTERNAL})


if __name__ == "__main__":
    unittest.main()
