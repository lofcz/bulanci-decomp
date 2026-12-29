"""Run with PYTHONPATH=scripts python -m unittest eh.funclets_test."""

import struct
import unittest

import check_matches
from eh.coff import parse
from eh.funclets import candidates
from eh.runtime import archive_helpers, verified_bindings
from verify_eh import verify_all


GAMING = "src/bulanci/CGaming.cpp"
LOBBY = "src/bulanci/CStartGame2.cpp"
MODAL = "?RunPauseDialog@CGaming@@QAEXXZ"
CTOR = "??0CStartGame2@@QAE@PAVCGame@@@Z"
LOCAL = (GAMING, MODAL, 0x41C290, 0x4773FB)
EXTERNAL = (LOBBY, CTOR, 0x4104F0, 0x4762C5)
WEAPON = "src/bulanci/CWeapon.cpp"
ENTITIES = "src/bulanci/GameEntities.cpp"
FRAME = "?OnFrameMarker@CWeapon@@UAEXPAVIDSImage@@G@Z"
INTERFACE = "?OnFrameMarker@ODSImage@@UAEXPAVIDSImage@@G@Z"
VIRTUAL = (ENTITIES, FRAME, 0x4212B0, 0x477B71)
CALLEES = (0x41CB70, 0x41A390, 0x417500, 0x41DB00)


class FuncletTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        manifest = check_matches.submissions()
        direct = (0x405560, 0x40FC20, 0x412520, 0x414790, 0x41D5F0)
        # The constructor installs the table in CWeapon. GetAmmoForKind and
        # the frame method share the separately compiled GameEntities unit.
        virtual = (0x418EF0, 0x416640, *CALLEES)
        sources = {manifest[k]["source"] for k in direct + virtual}
        rows = {k: r for k, r in manifest.items() if r["source"] in sources}
        cls.objects = {}
        errors = check_matches.verify(rows, jobs=1, objects=cls.objects)
        if errors:
            raise AssertionError(errors)
        # Withhold both primaries even after the corresponding source matches.
        # Keep their checked callers, first callees and one sibling in the lobby TU.
        cls.rows = {k: rows[k] for k in direct}
        cls.trusted = verified_bindings() | {r["symbol"]: k for k, r in cls.rows.items()}
        cls.coff = parse(cls.objects[GAMING])
        cls.virtual = {k: rows[k] for k in virtual}
        cls.frame = rows[VIRTUAL[2]]
        cls.external = verified_bindings() | archive_helpers(cls.virtual.values())
        cls.external.update({r["symbol"]: k for k, r in cls.virtual.items()})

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

    def test_virtual_requires_all_consecutive_calls_without_a_slot_binding(self):
        result = verify_all(self.virtual, self.objects)
        va = VIRTUAL[2]
        self.assertNotIn(va, result["rows"])
        self.assertFalse(any(n["va"] <= va < n["va"] + n["size"] for n in result["sections"]))
        proof = result["associated"][va]
        self.assertEqual(proof["status"], "exact", proof)
        self.assertEqual([(n["va"], n["size"]) for n in proof["sections"]],
                         [(0x477B50, 60), (0x4A8F1C, 60)])
        self.assertEqual(self.check(rows=self.virtual, trusted=self.external), {VIRTUAL})
        for name in ("??2@YAPAXI@Z", *(self.virtual[k]["symbol"] for k in CALLEES)):
            trusted = dict(self.external)
            del trusted[name]
            with self.subTest(name=name):
                self.assertFalse(self.check(rows=self.virtual, trusted=trusted))

    def test_submitted_override_supersedes_independent_proof(self):
        va = VIRTUAL[2]
        result = verify_all(self.virtual | {va: self.frame}, self.objects)
        self.assertEqual(result["rows"][va]["status"], "exact")
        self.assertNotIn(va, result["associated"])

    def test_marker_cannot_replace_inconsistent_call_evidence(self):
        rows = dict(self.virtual)
        row = rows[0x418EF0]
        rows[0x418EF0] = dict(row, bindings=row["bindings"] | {FRAME: VIRTUAL[2] + 1})
        self.assertFalse(self.check(rows=rows, trusted=self.external))

    def test_external_override_needs_the_constructor_and_its_read_only_data(self):
        obj = self.objects[WEAPON]
        coff = parse(obj)
        row = self.virtual[0x418EF0]
        ctor = coff.symbol(row["symbol"])
        start, = struct.unpack_from("<I", obj, 20 + 40 * (ctor.section - 1) + 20)
        data = coff.symbol("?machineGunMuzzleOffsets@CWeapon@@0QBUtagPOINT@@B")
        flags = 20 + 40 * (data.section - 1) + 36
        mutations = {"interface": obj.replace(INTERFACE.encode(), INTERFACE.replace("G@Z", "H@Z").encode())}
        for label, offset, mask in (("constructor", start, 1), ("writable", flags + 3, 0x80)):
            raw = bytearray(obj)
            raw[offset] ^= mask
            mutations[label] = bytes(raw)
        for label, altered in mutations.items():
            with self.subTest(mutation=label):
                self.assertNotEqual(altered, obj)
                self.assertFalse(self.check(rows=self.virtual, objects=self.objects | {WEAPON: altered},
                                            trusted=self.external))

    def test_virtual_rejects_wrong_interface_invalid_callee_and_shortened_prefix(self):
        obj = self.objects[ENTITIES]
        coff = parse(obj)
        primary = coff.sections[coff.symbol(FRAME).section]
        last = next(r for r in primary.relocations if r.symbol.name == self.virtual[0x41DB00]["symbol"])
        table, = struct.unpack_from("<I", obj, 8)
        data, relocs = struct.unpack_from("<II", obj, 20 + 40 * (primary.index - 1) + 20)
        xdata = coff.symbol("__ehfuncinfo$" + FRAME).section
        mutations = {name: obj.replace(name.encode(), name.replace("G@Z", "H@Z").encode())
                     for name in (FRAME, INTERFACE)}
        interior, base = [r for r in primary.relocations if r.symbol.name == "?machineGunMuzzleOffsets@CWeapon@@0QBUtagPOINT@@B"]
        # Preserve consistent section metadata while hiding the final call.
        decl, = [s for s in primary.symbols if s.name == primary.name and s.aux]
        count = primary.relocations.index(last)
        raw = bytearray(obj)
        struct.pack_into("<H", raw, 20 + 40 * (primary.index - 1) + 32, count)
        struct.pack_into("<H", raw, table + 18 * (decl.index + 1) + 4, count)
        mutations["truncated relocations"] = bytes(raw)
        for label, offset, value in (
            ("foreign section", table + 18 * last.symbol.index + 12, xdata),
            ("DIR32", relocs + 10 * primary.relocations.index(last) + 8, 6),
            ("prologue", data + last.offset - 2, 0),
            ("interior addend", data + interior.offset, 8),
            ("base addend", data + base.offset, 4),
        ):
            raw = bytearray(obj)
            struct.pack_into("<H", raw, offset, value)
            mutations[label] = bytes(raw)
        for label, altered in mutations.items():
            with self.subTest(mutation=label):
                self.assertNotEqual(altered, obj)
                self.assertFalse(self.check(rows=self.virtual, objects=self.objects | {ENTITIES: altered},
                                            trusted=self.external))


if __name__ == "__main__":
    unittest.main()
