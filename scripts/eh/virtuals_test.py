"""VC8 comparison-only virtual method folds and their evidence requirements."""

import struct
import unittest
from collections import defaultdict

import check_matches
from eh.coff import parse
from eh.virtuals import Virtuals, _void_words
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
        alias = "?OnShow@CDSView@@UAEXE@Z"
        other = "?Another@CDSView@@UAEXE@Z"
        incompatible = "?OnShow@CDSView@@UAEIE@Z"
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
