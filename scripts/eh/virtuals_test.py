"""VC8 comparison-only virtual method folds and their evidence requirements."""

import struct
import unittest
from collections import defaultdict

import check_matches
from eh.coff import parse
from eh.virtuals import Virtuals, _compatible, _void_words
from verify_rtti import verify_all


class VirtualTest(unittest.TestCase):
    view = "??1CDSView@@UAE@XZ"
    owner = "?Serialize@CDSScript@@UAEXPAVIDSStream@@@Z"
    release = "?ReleaseObject@CDSObject@@UAEXXZ"
    adjustor = "?ReleaseObject@CDSChain@@W3AEXXZ"
    alias = "?ReleaseObject@CDSView@@W3AEXXZ"
    table = "??_7CDSView@@6BCDSObject@@@"
    streamable = "??_7CDSView@@6BIDSStreamable@@@"

    @classmethod
    def setUpClass(cls):
        names = {
            cls.view,
            cls.owner,
            cls.release,
            cls.adjustor,
            "?ReleaseObject@CDSView@@WBA@AEXXZ",
        }
        cls.rows = {k: r for k, r in check_matches.submissions().items() if r["symbol"] in names}
        cls.by_name = {r["symbol"]: va for va, r in cls.rows.items()}
        cls.objects = {}
        errors = check_matches.verify(cls.rows, objects=cls.objects)
        if errors or names != cls.by_name.keys():
            raise AssertionError((errors, names - cls.by_name.keys()))
        cls.src = cls.rows[cls.by_name[cls.view]]["source"]
        cls.coff = parse(cls.objects[cls.src])

    def without(self, symbol):
        return {k: r for k, r in self.rows.items() if r["symbol"] != symbol}

    def test_installed_method_needs_owner_and_table_reference(self):
        report = verify_all(self.rows, self.objects)
        self.assertIn(self.owner, report["tables"][self.table]["slots"]["folded_slots"].values())
        for missing in (self.owner, self.view):
            report = verify_all(self.without(missing), self.objects)
            self.assertNotIn(
                self.owner, report["tables"][self.table]["slots"]["folded_slots"].values()
            )

    def test_complete_relocated_adjustor_needs_both_checked_owners(self):
        report = verify_all(self.rows, self.objects)
        self.assertEqual(
            report["tables"][self.streamable]["slots"]["folded_slots"][8], self.adjustor
        )
        for missing in (self.release, self.adjustor):
            report = verify_all(self.without(missing), self.objects)
            self.assertIn(self.alias, report["tables"][self.streamable]["slots"]["unknown"])

    def test_changed_adjustor(self):
        sec = self.coff.symbol(self.alias).section
        raw = self.objects[self.src]
        data, reloc = struct.unpack_from("<II", raw, 20 + 40 * (sec - 1) + 20)
        for offset, value in ((data, raw[data] ^ 1), (reloc + 8, 6)):
            broken = bytearray(raw)
            broken[offset] = value
            with self.subTest(offset=offset):
                result = verify_all(self.rows, {**self.objects, self.src: bytes(broken)})
                self.assertIn(self.alias, result["tables"][self.streamable]["slots"]["unknown"])

    def test_no_proof_from_mismatched_table_address(self):
        candidate = Virtuals()
        address = self.rows[self.by_name[self.view]]["bindings"][self.table]
        candidate.collect(self.coff, {self.table: address}, lambda table: address + 4)
        self.assertFalse(candidate.installed)

    def test_installed_method_must_match_argument_width(self):
        self.assertEqual(_void_words("UAEXPAVIDSImage@@0@Z"), 2)
        self.assertIsNone(_void_words("UAEXPAVIDSImage@@1@Z"))
        self.assertIsNone(_void_words("UAEXI0@Z"))
        self.assertEqual(_void_words("UAEX_N@Z"), 1)
        self.assertEqual(_void_words("UAEXHHH_N0@Z"), 5)
        self.assertIsNone(_void_words("UAEXN@Z"))
        candidate = Virtuals()
        source = self.rows[self.by_name[self.owner]]["source"]
        candidate.collect(parse(self.objects[source]), {}, None)
        public = {self.owner: self.by_name[self.owner]}
        for arg in ("N", "X", "HH", "UValue@@"):
            with self.subTest(arg=arg):
                changed = f"?OnShow@CDSView@@UAEX{arg}@Z"
                candidate.copies[changed] = candidate.copies[self.owner].copy()
                candidate.installed.add(changed)
                result = candidate.resolve(self.rows, public, defaultdict(set), public)
                self.assertNotIn(changed, result)

    def test_ambiguous_owner_and_incompatible_result(self):
        candidate = Virtuals()
        raw = parse(self.objects[self.rows[self.by_name[self.owner]]["source"]])
        candidate.collect(raw, {}, None)
        alias = "?OnShow@CDSView@@UAEX_N@Z"
        other = "?Another@CDSView@@UAEXE@Z"
        incompatible = "?OnShow@CDSView@@UAEI_N@Z"
        for name in (alias, other, incompatible):
            candidate.copies[name] = candidate.copies[self.owner].copy()
            candidate.installed.add(name)
        public = {self.owner: self.by_name[self.owner]}
        references = defaultdict(set)
        result = candidate.resolve(self.rows, public, references, public)
        self.assertEqual(result[alias], self.owner)
        self.assertNotIn(incompatible, result)
        public[other] = self.by_name[self.release]
        self.assertNotIn(alias, candidate.resolve(self.rows, public, references, public))


class WordResultTest(unittest.TestCase):
    source = "src/bulanci/CDSFlxFile.cpp"
    table = "??_7CDSFlxFile@@6BIDSVideoSource@@@"
    getter = "?GetInterfaceTypeInfo@IDSVideoSource@@UAEPAUCDSClassRegistry@@XZ"
    alias = "?CreateCursor@CDSFlxFile@@UAEIXZ"
    owner = "?Open@CDSWav@@UAEIXZ"

    @classmethod
    def setUpClass(cls):
        sources = {cls.source, "src/bulanci/CDSWav.cpp"}
        peers = {
            cls.getter,
            "?GetOwner@CDSChain@@UAEPAVCDSObject@@XZ",
            "?Serialize@CDSScript@@UAEXPAVIDSStream@@@Z",
        }
        cls.rows = {
            k: r for k, r in check_matches.submissions().items()
            if r["source"] in sources or r["symbol"] in peers
        }
        cls.objects = {}
        errors = check_matches.verify(cls.rows, objects=cls.objects)
        if errors:
            raise AssertionError(errors)

    def test_matching_signature_requires_alias_table_and_checked_owner(self):
        report = verify_all(self.rows, self.objects)
        table = report["tables"][self.table]
        self.assertEqual(table["status"], "exact", table)
        self.assertEqual(table["slots"]["folded_slots"][20], self.owner)
        self.assertEqual(report["table_bindings"][self.table], table["va"])
        for missing in (self.owner, "?CreateObject@CDSFlxFile@@SAPAXXZ"):
            with self.subTest(missing=missing):
                rows = {k: r for k, r in self.rows.items() if r["symbol"] != missing}
                report = verify_all(rows, self.objects)
                self.assertIn(self.alias, report["tables"][self.table]["slots"]["unknown"])
                self.assertNotIn(self.table, report["table_bindings"])
        rows = {k: r for k, r in self.rows.items() if r["symbol"] != "?CreateObject@CDSWav@@SAPAXXZ"}
        table = verify_all(rows, self.objects)["tables"][self.table]
        self.assertEqual(table["slots"]["folded_slots"][20], self.owner)

    def test_video_table_requires_checked_interface_getter(self):
        rows = {k: r for k, r in self.rows.items() if r["symbol"] != self.getter}
        report = verify_all(rows, self.objects)
        slots = report["tables"][self.table]["slots"]
        self.assertIn(self.getter, slots["unknown"])
        self.assertEqual(slots["folded_slots"][20], self.owner)
        self.assertNotIn(self.table, report["table_bindings"])

    def test_changed_return_body(self):
        raw = bytearray(self.objects[self.source])
        sec = parse(raw).symbol(self.alias).section
        (data,) = struct.unpack_from("<I", raw, 20 + 40 * (sec - 1) + 20)
        raw[data] ^= 1
        report = verify_all(self.rows, {**self.objects, self.source: bytes(raw)})
        self.assertIn(self.alias, report["tables"][self.table]["slots"]["unknown"])
        self.assertNotIn(self.table, report["table_bindings"])

    def test_return_width_calling_convention_arguments_and_relocations(self):
        pair = {self.alias, self.owner}
        self.assertTrue(_compatible(self.alias, self.owner, (), pair))
        self.assertTrue(_compatible(self.owner, self.alias, (), pair))
        pointer = "?Open@Example@@UAEPAXXZ"
        mixed = {self.alias, pointer}
        self.assertTrue(_compatible(self.alias, pointer, (), mixed))
        self.assertTrue(_compatible(pointer, self.alias, (), mixed))
        self.assertFalse(_compatible(self.alias, pointer, (), {self.alias}))
        self.assertFalse(_compatible(self.alias, pointer, (), {pointer}))
        self.assertFalse(_compatible(self.alias, pointer, ((1, "?callee"),), mixed))
        for signature in ("UAEXXZ", "UAENXZ", "UAEGXZ", "UAE_JXZ", "UAAIXZ", "UAEII@Z"):
            with self.subTest(signature=signature):
                other = "?Other@Example@@" + signature
                self.assertFalse(_compatible(other, self.owner, (), pair | {other}))
