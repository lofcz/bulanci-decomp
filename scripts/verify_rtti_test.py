"""VC8 metadata integration tests. Run python scripts/verify_rtti_test.py."""

import struct
import unittest
from unittest.mock import patch

import check_matches
import match_leaf as leaf
import verify_crt
from eh.coff import parse
from eh.owners import verify_owners
from eh.pe_rtti import build_index
from eh.rtti import verify_hierarchy, verify_rtti
from eh.vtables import extract
from verify_rtti import _purecall, verify_all


class PurecallTest(unittest.TestCase):
    def test_crt_only(self):
        address = _purecall()
        self.assertEqual(verify_all({}, {})["summary"]["owners"], 0)
        with self.assertRaisesRegex(ValueError, "conflicting __purecall"):
            verify_all({}, {}, {"__purecall": address + 1})

    def test_unverified_entry(self):
        entry = {"symbol": "__purecall", "symbol_offset": 0, "kind": "code", "va": 1}
        for sections in ([], [entry, entry], [dict(entry, kind="data")],
                         [dict(entry, symbol_offset=1)], [dict(entry, symbol="_other")]):
            with (
                patch.object(verify_crt, "verify_all", return_value={"sections": sections}),
                self.assertRaisesRegex(ValueError, "invalid CRT"),
            ):
                _purecall()


class MetadataTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.raw = leaf.compile_unit(leaf.ROOT / "src/bulanci/CDSGZipStreamData.cpp")
        cls.obj = parse(cls.raw)
        cls.tables = extract(cls.obj)
        (cls.table,) = [
            t for t in cls.tables if t.name == "??_7CDSGZipStreamData@@6BIDSReferenced@@@"
        ]
        index = build_index()
        cls.pe = {
            t["offset"]: t
            for t in index["vtables"].values()
            if t["name"] == ".?AVCDSGZipStreamData@@"
        }
        (cls.hierarchy,) = [
            b["hierarchy"]
            for b in index["bases"].values()
            if index["types"][b["type"]]["name"] == ".?AVIDSReferenced@@" and not b["mdisp"]
        ]
        cls.root = "??_R3IDSReferenced@@8"

    def change(self, offset, value, fmt="I"):
        copy = bytearray(self.raw)
        struct.pack_into("<" + fmt, copy, offset, value)
        self.assertNotEqual(copy, self.raw)
        return bytes(copy)

    def test_static_callback_scope(self):
        # Model two units emitting the same private cleanup name at separate
        # verified one-byte callback addresses. Neither is a public binding.
        callbacks = [(va, r) for va, r in check_matches.submissions().items()
                     if r["source"].endswith("/CDSGZipStreamData.cpp")
                     and r["symbol"].startswith("??__F") and r["size"] == 1]
        (va, first), (vb, second) = callbacks[:2]
        name = first["symbol"]
        private = self.obj.symbol(name)
        self.assertEqual(private.storage, 3)
        rows = {va: first, vb: {**second, "symbol": name, "source": "other.cpp"}}
        objects = {first["source"]: self.raw, "other.cpp": self.raw}
        self.assertNotIn(name, verify_owners(rows, objects)[0])
        with self.assertRaisesRegex(ValueError, "duplicate owner symbol"):
            verify_owners({va: first, vb: {**second, "symbol": name}}, objects)
        (symbols,) = struct.unpack_from("<I", self.raw, 8)
        external = self.change(symbols + 18 * private.index + 16, 2, "B")
        for pair in [(external, external), (external, self.raw), (self.raw, external)]:
            with self.assertRaisesRegex(ValueError, "duplicate owner symbol"):
                verify_owners(rows, dict(zip(objects, pair)))

    def test_batch_deduplicates_shared_graphs_and_excludes_prior_credit(self):
        source = "src/bulanci/CDSGZipStreamData.cpp"
        rows = {
            k: r
            for k, r in check_matches.submissions().items()
            if r["source"] == source and r["symbol"].startswith("?GetObjectClassTable@")
        }
        self.assertTrue(rows)
        objects = {source: self.raw}
        result = verify_all(rows, objects)
        self.assertEqual(result["hierarchies"][self.root]["status"], "exact")
        self.assertEqual(result["tables"][self.table.name]["va"], self.pe[4]["va"])
        sections = result["sections"]
        self.assertEqual(len(sections), len({s["va"] for s in sections}))
        self.assertEqual(result["data_bytes"], sum(s["size"] for s in sections))
        self.assertEqual(verify_all(rows, objects, reserved=sections)["data_bytes"], 0)
        with self.assertRaises(ValueError):
            verify_all(rows, {})
        va = next(iter(rows))
        with self.assertRaises(ValueError):
            verify_all(rows, objects, {rows[va]["symbol"]: va + 1})

    def test_conflicting_base_rejects_both_copies_and_dependent_tables(self):
        source = "src/bulanci/CDSGZipStreamData.cpp"
        callbacks = [(va, r) for va, r in check_matches.submissions().items()
                     if r["source"] == source and r["symbol"].startswith("??__F")]
        (va, first), (vb, second) = callbacks[:2]
        other = "src/bulanci/other.cpp"
        rows = {va: first, vb: {**second, "source": other}}
        section = self.obj.symbol(self.root).section
        (offset,) = struct.unpack_from("<I", self.raw, 20 + 40 * (section - 1) + 20)
        changed = self.change(offset + 4, 5)
        for pair in ((changed, self.raw), (self.raw, changed)):
            report = verify_all(rows, dict(zip((source, other), pair)))
            self.assertEqual(report["conflicting_definitions"], [self.root])
            self.assertEqual(report["hierarchies"][self.root]["status"], "blocked")
            self.assertEqual(report["tables"][self.table.name]["status"], "blocked")
            self.assertNotIn(self.table.name, report["table_bindings"])
            credited = {r["symbol"] for r in report["sections"]}
            self.assertNotIn(self.root, credited)
            self.assertNotIn(self.table.locator, credited)
            self.assertIn("??_R3CDSObject@@8", credited)

    def test_secondary_table(self):
        table = self.table
        graph = verify_rtti(self.obj, table.locator, self.pe[4]["locator"])
        self.assertEqual(graph[0]["symbol"], table.locator)
        self.assertEqual(len(graph), 19)
        typo = table.locator.replace("IDSReferenced", "IDSReferencEd")
        with self.assertRaises(ValueError):
            verify_rtti(
                self.raw.replace(table.locator.encode(), typo.encode()), typo, self.pe[4]["locator"]
            )
        self.assertEqual(
            {t.object_offset for t in self.tables if t.name.startswith("??_7CDSGZipStreamData@@")},
            set(self.pe),
        )
        self.assertEqual((table.object_offset, table.offset, table.size), (4, 4, 20))
        self.assertEqual([s.offset for s in table.slots], [0, 4, 8, 12])
        self.assertTrue(table.slots[0].target.startswith("?GetInterfaceTypeInfo@IDSReferenced@@"))
        with self.assertRaises(ValueError):
            verify_rtti(self.obj, table.locator, self.pe[0]["locator"])

    def test_conflicting_parent_reference_blocks_child(self):
        source = "src/bulanci/CDSGZipStreamData.cpp"
        ((va, row),) = [
            (k, r)
            for k, r in check_matches.submissions().items()
            if r["source"] == source and r["symbol"].startswith("?GetObjectClassTable@")
        ]
        owner = self.obj.symbol(row["symbol"])
        (ref,) = self.obj.sections[owner.section].relocations
        (reloc,) = struct.unpack_from("<I", self.raw, 20 + 40 * (owner.section - 1) + 24)
        # Keep the relocated owner bytes identical but bind a hierarchy to its registry entry.
        bad = self.change(reloc + 4, self.obj.symbol(self.root).index)
        altered = {**row, "bindings": {self.root: row["bindings"][ref.symbol.name]}}
        result = verify_all({va: altered}, {source: bad})
        self.assertEqual(result["hierarchies"][self.root]["status"], "blocked")
        self.assertNotIn(self.root, {s["symbol"] for s in result["sections"]})

    def test_bad_table_relocations(self):
        table = self.table
        data, rel = struct.unpack_from("<II", self.raw, 20 + 40 * (table.section - 1) + 20)
        other = next(t for t in self.tables if t.object_offset == 0)
        for case, broken in [
            ("foreign locator", self.change(rel + 4, self.obj.symbol(other.locator).index)),
            ("duplicate slot", self.change(rel + 10, 0)),
            ("slot addend", self.change(data + 4, 1)),
            ("REL32", self.change(rel + 18, 20, "H")),
        ]:
            with self.subTest(case=case), self.assertRaises(ValueError):
                extract(parse(broken))

    def test_common_symbol_cannot_supply_a_function(self):
        (symbols,) = struct.unpack_from("<I", self.raw, 8)
        external = next(s for s in self.table.slots if not self.obj.symbols[s.symbol_index].section)
        broken = self.change(symbols + 18 * external.symbol_index + 8, 1)
        with self.assertRaises(ValueError):
            extract(parse(broken))

    def test_shared_interface_hierarchy(self):
        rows = verify_hierarchy(self.obj, self.root, self.hierarchy)
        self.assertEqual(len(rows), 8)
        self.assertEqual(rows[0]["symbol"], self.root)
        self.assertEqual(
            {r["symbol"] for r in rows if r["kind"] == "TypeDescriptor"},
            {"??_R0?AVIDSInterface@@@8", "??_R0?AVIDSReferenced@@@8"},
        )
        for row in rows:
            with self.subTest(symbol=row["symbol"]):
                (data,) = struct.unpack_from("<I", self.raw, 20 + 40 * (row["section"] - 1) + 20)
                end = data + row["size"] - 1
                broken = self.change(end, self.raw[end] ^ 1, "B")
                with self.assertRaises(ValueError):
                    verify_hierarchy(broken, self.root, self.hierarchy)
                with self.assertRaises(ValueError):
                    verify_hierarchy(
                        self.obj, self.root, self.hierarchy, {row["symbol"]: row["va"] + 4}
                    )


class WholeTableTest(unittest.TestCase):
    def test_folded_method_needs_checked_thunk_and_identical_body(self):
        source = "src/bulanci/CDSFileStream.cpp"
        alias = "?GetOwner@CDSFileStream@@UAEPAVCDSObject@@XZ"
        owner = "?GetOwner@CDSChain@@UAEPAVCDSObject@@XZ"
        name = "??_7CDSFileStream@@6BIDSReferenced@@@"
        rows = {
            k: r
            for k, r in check_matches.submissions().items()
            if r["symbol"] == owner
            or (
                r["source"] == source
                and (alias in r["bindings"] or r["symbol"].startswith("??_ECDSFileStream@@W"))
            )
        }
        objects = {}
        self.assertEqual(check_matches.verify(rows, objects=objects), {})

        def proof(subset, units):
            return verify_all(subset, units)["tables"][name]["slots"]

        self.assertIn(owner, proof(rows, objects)["folded_slots"].values())
        unwitnessed = {k: r for k, r in rows.items() if alias not in r["bindings"]}
        self.assertIn(alias, proof(unwitnessed, objects)["unknown"])
        raw = bytearray(objects[source])
        sec = parse(objects[source]).symbol(alias).section
        (data,) = struct.unpack_from("<I", raw, 20 + 40 * (sec - 1) + 20)
        raw[data] ^= 1
        self.assertIn(alias, proof(rows, {**objects, source: bytes(raw)})["unknown"])

    def test_vendor_objects_are_excluded_before_symbol_resolution(self):
        rows = {k: {"source": f"third_party/lib/{k}.c", "symbol": "helper"} for k in (1, 2)}
        result = verify_all(rows, lambda source: self.fail(source))
        self.assertEqual(result["summary"]["owners"], 0)
        self.assertEqual(result["sections"], [])

    def test_inherited_secondary_locator(self):
        obj = parse(leaf.compile_unit(leaf.ROOT / "src/bulanci/CMina.cpp"))
        (table,) = [t for t in extract(obj) if t.name == "??_7CMina@@6BCAnim@@@"]
        (anchor,) = [
            r
            for r in build_index()["vtables"].values()
            if r["name"] == ".?AVCMina@@" and r["offset"] == table.object_offset
        ]
        graph = verify_rtti(obj, table.locator, anchor["locator"])
        self.assertEqual(graph[0]["symbol"], table.locator)

    def test_chain_streamable_requires_every_owner(self):
        src = "src/bulanci/CDSChain.cpp"
        name = "??_7CDSChain@@6BIDSStreamable@@@"
        sources = {src, "src/bulanci/CDSStreams.cpp"}
        unit = {va: r for va, r in check_matches.submissions().items() if r["source"] in sources}
        objects = {}
        errors = check_matches.verify(unit, objects=objects)
        (table,) = [t for t in extract(parse(objects[src])) if t.name == name]
        targets = {s.target for s in table.slots}
        rows = {va: r for va, r in unit.items() if r["symbol"] in targets}
        self.assertEqual(len(rows), 6)
        self.assertFalse(rows.keys() & errors.keys(), errors)
        exact = verify_all(rows, objects)
        proof = exact["tables"][name]
        self.assertEqual(proof["status"], "exact", proof)
        (section,) = [n for n in exact["sections"] if n["symbol"] == name]
        self.assertEqual((section["va"], section["size"]), (proof["va"] - 4, 28))

        removed = rows.pop(next(va for va, row in rows.items() if row["source"] == src))
        partial = verify_all(rows, objects)
        proof = partial["tables"][name]
        self.assertEqual(proof["status"], "locator_only")
        self.assertEqual(proof["slots"]["unknown"], [removed["symbol"]])
        self.assertNotIn(section, partial["sections"])
        self.assertEqual(exact["data_bytes"] - partial["data_bytes"], section["size"])


class WeakTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        rows = check_matches.submissions()
        cls.src = rows[0x4349A0]["source"]
        cls.name = "??_7CDSResourceSign@@6BCDSObject@@@"
        unit = {va: r for va, r in rows.items() if r["source"] == cls.src}
        cls.objects = {}
        errors = check_matches.verify(unit, objects=cls.objects)
        cls.raw = cls.objects[cls.src]
        cls.obj = parse(cls.raw)
        (cls.table,) = [t for t in extract(cls.obj) if t.name == cls.name]
        (cls.weak,) = [s for s in cls.table.slots if s.fallback]
        targets = {s.fallback or s.target for s in cls.table.slots}
        cls.rows = {va: r for va, r in unit.items() if r["symbol"] in targets}
        if len(cls.rows) != 3 or cls.rows.keys() & errors.keys():
            raise AssertionError(errors)
        (cls.scalar,) = [va for va, r in cls.rows.items() if r["symbol"] == cls.weak.fallback]
        cls.other = next(va for va in cls.rows if va != cls.scalar)

    def test_exact(self):
        self.assertEqual(self.weak.target, "??_ECDSResourceSign@@UAEPAXI@Z")
        self.assertEqual(self.weak.fallback, "??_GCDSResourceSign@@UAEPAXI@Z")
        result = verify_all(self.rows, self.objects)
        table = result["tables"][self.name]
        self.assertEqual(table["status"], "exact", table)
        self.assertEqual(result["table_bindings"][self.name], table["va"])
        reserved = verify_all(self.rows, self.objects, reserved=result["sections"])
        self.assertNotIn(self.name, reserved["table_bindings"])
        (section,) = [s for s in result["sections"] if s["symbol"] == self.name]
        self.assertEqual((section["va"], section["size"]), (table["va"] - 4, 16))

    def reject(self, result):
        self.assertEqual(result["tables"][self.name]["status"], "locator_only")
        self.assertNotIn(self.name, result["table_bindings"])
        self.assertNotIn(self.name, {s["symbol"] for s in result["sections"]})

    def test_untracked_fallback(self):
        rows = dict(self.rows)
        del rows[self.scalar]
        self.reject(verify_all(rows, self.objects))

    def test_strong_override(self):
        # A conflicting explicit target cannot be rescued by a matching weak default.
        self.reject(verify_all(self.rows, self.objects, {self.weak.target: self.other}))

    def test_wrong_weak_auxiliary(self):
        # Keep names and slot relocations intact, change only COFF's fallback pointer.
        raw = bytearray(self.raw)
        (symbols,) = struct.unpack_from("<I", raw, 8)
        aux = symbols + 18 * (self.weak.symbol_index + 1)
        other = self.obj.symbol(self.rows[self.other]["symbol"])
        struct.pack_into("<I", raw, aux, other.index)
        try:
            result = verify_all(self.rows, {self.src: bytes(raw)})
        except ValueError:
            return
        self.reject(result)

    def test_search_alias(self):
        raw = bytearray(self.raw)
        (symbols,) = struct.unpack_from("<I", raw, 8)
        aux = symbols + 18 * (self.weak.symbol_index + 1)
        self.assertEqual(struct.unpack_from("<I", raw, aux + 4)[0], 2)
        struct.pack_into("<I", raw, aux + 4, 3)
        with self.assertRaisesRegex(ValueError, "invalid weak fallback"):
            verify_all(self.rows, {self.src: bytes(raw)})

    def test_untracked_strong_definition(self):
        # Give a different deleting destructor definition the same name as the weak symbol.
        raw = bytearray(self.raw)
        (symbols,) = struct.unpack_from("<I", raw, 8)
        strong = next(
            s
            for s in self.obj.symbols.values()
            if s.storage == 2 and s.section > 0 and s.name.startswith("??_ECDSResourceSign@@W")
        )
        start = symbols + 18 * strong.index
        weaker = symbols + 18 * self.weak.symbol_index
        raw[start : start + 8] = raw[weaker : weaker + 8]
        with self.assertRaisesRegex(ValueError, "2 COFF symbols"):
            verify_all(self.rows, {self.src: bytes(raw)})


if __name__ == "__main__":
    unittest.main()
