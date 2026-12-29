"""Integration tests with the tracked manifest and VC8. Run python scripts/verify_eh_test.py."""

import struct
import unittest
from unittest.mock import patch

import check_matches
import match_leaf as leaf
import verify_crt
from eh import coff, runtime
from verify_eh import unique_sections, verify_all, verify_owner


class CoverageTest(unittest.TestCase):
    def test_independent_pair_never_supplies_a_parent(self):
        manifest = check_matches.submissions()
        modal = 0x41C290
        # A checked caller, first callee and cleanup target. Withhold the
        # primary even when its full body is available in the manifest.
        rows = {k: manifest[k] for k in (0x41D5F0, 0x412520, 0x407E10)}
        sources = {r["source"] for r in rows.values()}
        full = {k: r for k, r in manifest.items() if r["source"] in sources}
        objects = {}
        self.assertEqual(check_matches.verify(full, jobs=1, objects=objects), {})
        direct = verify_all({**rows, modal: manifest[modal]}, objects)
        self.assertNotIn(modal, direct["associated"])
        baseline = verify_all(rows, objects)
        proof = baseline["associated"][modal]
        self.assertEqual(proof["status"], "exact", proof)
        self.assertEqual(proof["sections"], direct["rows"][modal]["sections"])
        self.assertNotIn(modal, baseline["rows"])
        self.assertEqual(baseline["sections"], direct["sections"])
        self.assertFalse(any(s["va"] <= modal < s["va"] + s["size"] for s in baseline["sections"]))

        # The prologue still matches in both cases. Both children are lost
        # when either the final handler byte or the state table differs.
        src = manifest[modal]["source"]
        for section in proof["sections"]:
            raw = bytearray(objects[src])
            pos, = struct.unpack_from("<I", raw, 20 + 40 * (section["section"] - 1) + 20)
            raw[pos + section["size"] - 1] ^= 1
            result = verify_all(rows, {**objects, src: bytes(raw)})
            self.assertEqual(result["associated"][modal]["status"], "blocked")
            for child in proof["sections"]:
                self.assertNotIn(child["va"], {r["va"] for r in result["sections"]})
        for omitted in rows:
            result = verify_all({k: r for k, r in rows.items() if k != omitted}, objects)
            self.assertFalse(result["associated"].get(modal, {}).get("sections"))

    def test_archive_helpers_need_complete_unambiguous_members(self):
        helpers = runtime.archive_helpers()
        name = "__CxxThrowException@8"
        with self.assertRaisesRegex(ValueError, "overlapping EH runtime"):
            runtime.archive_helpers([{"va": helpers[name], "size": 1}])
        rows = verify_crt.load_records()
        helper = next(r for r in rows if r["symbol"] == name)
        for invalid in (rows + [helper], [r for r in rows if r["member"] != helper["member"]],
                        [r for r in rows if r["symbol"] in helpers]):
            with patch.object(verify_crt, "load_records", return_value=invalid), self.assertRaises(ValueError):
                runtime.archive_helpers()

    def test_vendor_objects_never_supply_engine_bindings(self):
        rows = {k: {"source": f"third_party/lib/{k}.c", "symbol": "helper"} for k in (1, 2)}
        result = verify_all(rows, lambda source: self.fail(source))
        self.assertEqual(result["rows"], {})
        self.assertEqual(result["sections"], [])

    def test_two_throws_share_one_complete_graph(self):
        source = "src/bulanci/CDSApiException.cpp"
        root = "__TI4PAVCDSApiException@@"
        helper = "__CxxThrowException@8"
        rows = {va: r for va, r in check_matches.submissions().items()
                if r["source"] == source and root in r["bindings"]}
        self.assertGreaterEqual(len(rows), 2)
        obj = leaf.compile_unit(leaf.ROOT / source)
        result = verify_all(rows, {source: obj})
        with self.assertRaisesRegex(ValueError, "trusted conflict"):
            verify_all(rows, {source: obj}, {helper: runtime.archive_helpers()[helper] + 1})
        graphs = [result["throws"][va][0] for va in rows]
        self.assertTrue(all(g["status"] == "exact" for g in graphs), graphs)
        nodes = graphs[0]["sections"]
        self.assertEqual(len(nodes), 10)
        self.assertEqual(sum(s["kind"] == "ThrowInfo" for s in result["sections"]), 1)

        # A corrupt leaf must invalidate the entire graph for both callers.
        leaf_node = next(n for n in nodes if n["kind"] == "TypeDescriptor")
        start, = struct.unpack_from("<I", obj, 20 + 40 * (leaf_node["section"] - 1) + 20)
        broken = bytearray(obj)
        broken[start + leaf_node["size"] - 1] ^= 1
        result = verify_all(rows, {source: bytes(broken)})
        for va in rows:
            self.assertEqual(result["throws"][va][0]["status"], "blocked")
        self.assertFalse(any(s["kind"] == "ThrowInfo" for s in result["sections"]))

    def test_conflicting_definition_invalidates_other_units_throws_and_catches(self):
        manifest = check_matches.submissions()
        catch, first, second = 0x401AF0, 0x401D80, 0x4127D0
        rows = {va: manifest[va] for va in (catch, first, second)}
        sources = {r["source"] for r in rows.values()}
        full = {va: r for va, r in manifest.items() if r["source"] in sources}
        objects = {}
        self.assertEqual(check_matches.verify(full, jobs=2, objects=objects), {})
        baseline = verify_all(rows, objects)
        self.assertEqual(baseline["rows"][catch]["status"], "exact")
        self.assertTrue(all(baseline["throws"][va][0]["status"] == "exact" for va in (first, second)))

        # Both units emit the same descriptor. A successful replay of the
        # first unit cannot tell us which copy the linker selected.
        name = "??_R0PAVCDSException@@@8"
        source = rows[second]["source"]
        obj = bytearray(objects[source])
        sec = coff.parse(obj).symbol(name).section
        offset, = struct.unpack_from("<I", obj, 20 + 40 * (sec - 1) + 20)
        obj[offset + 8] ^= 1
        for order in (rows, dict(reversed(rows.items()))):
            report = verify_all(order, {**objects, source: bytes(obj)})
            self.assertEqual(report["conflicting_definitions"], [name])
            self.assertEqual(report["rows"][catch]["status"], "blocked")
            for va in (first, second):
                self.assertTrue(all(g["status"] == "blocked" for g in report["throws"][va]))
            self.assertEqual(report["sections"], [])

        # A conflicting type_info declaration changes no descriptor bytes
        # or relocation names. Reject both copies even in that case.
        original = objects[source]
        vf = coff.parse(original).symbol("??_7type_info@@6B@")
        symbols, = struct.unpack_from("<I", original, 8)
        for field, fmt in ((8, "I"), (12, "h"), (14, "H"), (16, "B")):
            obj = bytearray(original)
            struct.pack_into("<" + fmt, obj, symbols + 18 * vf.index + field, 1)
            report = verify_all(rows, {**objects, source: bytes(obj)})
            self.assertIn(name, report["conflicting_definitions"])
            self.assertEqual(report["sections"], [])

    def test_shared_metadata_and_overlap(self):
        rows = {va: {"size": 8} for va in (100, 200)}
        owners = {va: {"status": "none"} for va in rows}
        node = {"va": 400, "size": 20, "kind": "TypeDescriptor", "symbol": "type"}
        graphs = {va: [{"status": "exact", "sections": [{**node, "section": i}]}]
                  for i, va in enumerate(rows, 1)}
        self.assertEqual(unique_sections(rows, owners, graphs),
                         [{"va": 400, "size": 20, "kind": "TypeDescriptor"}])
        graphs[200][0]["sections"][0]["va"] += 4
        self.assertEqual(unique_sections(rows, owners, graphs), [])
        self.assertTrue(all(g[0]["status"] == "blocked" for g in graphs.values()))

    def test_parent_overlap_removes_whole_pair(self):
        rows = {100: {"size": 16}}
        owners = {100: {"status": "exact", "sections": [
            {"va": 115, "size": 30, "kind": ".text$x"},
            {"va": 400, "size": 36, "kind": ".xdata$x"}]}}
        self.assertEqual(unique_sections(rows, owners, {}), [])
        self.assertEqual(owners[100]["sections"], [])


class VerifyOwnerTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        source = "src/bulanci/CWindow.cpp"
        rows = {r["symbol"]: r for r in check_matches.submissions().values()
                if r["source"] == source}
        cls.row = rows["?CreateObject@CWindow@@SAPAXXZ"]
        cls.handler = "__ehhandler$" + cls.row["symbol"]
        cls.info = "__ehfuncinfo$" + cls.row["symbol"]
        cls.other = "__ehhandler$??1CWindow@@UAE@XZ"
        cls.scalar = rows["??_GCWindow@@UAEPAXI@Z"]
        cls.obj = leaf.compile_unit(leaf.ROOT / source)
        cls.coff = coff.parse(cls.obj)
        cls.trusted = runtime.verified_bindings()
        # The deleting destructor independently calls the same allocator helper.
        for row in (cls.row, cls.scalar):
            va = check_matches.number(row["va"])
            _, code = leaf.function(cls.obj, va, row["symbol"], row["bindings"])
            if code != leaf.original(va, row["size"]):
                raise AssertionError("stale manifest entry " + row["symbol"])
        cls.trusted["??3@YAXPAX@Z"] = cls.scalar["bindings"]["??3@YAXPAX@Z"]

    def reject(self, obj, row, trusted):
        result = verify_owner(obj, row, trusted)
        self.assertEqual(result["status"], "blocked", result)
        self.assertTrue(result["reason"])
        self.assertEqual(result["sections"], [])

    def header(self, name):
        return 20 + 40 * (self.coff.symbol(name).section - 1)

    def flip(self, name, offset):
        data, = struct.unpack_from("<I", self.obj, self.header(name) + 20)
        copy = bytearray(self.obj)
        copy[data + offset] ^= 1
        return bytes(copy)

    def test_exact_owner_and_sibling(self):
        result = verify_owner(self.obj, self.row, self.trusted)
        self.assertEqual(result["status"], "exact", result)
        sections = result["sections"]
        self.assertEqual(len(sections), 2)
        self.assertEqual({s["kind"] for s in sections}, {".text$x", ".xdata$x"})
        for name, anchor in [(self.handler, self.row["bindings"][self.handler]),
                             (self.info, result["funcinfo"])]:
            sym = self.coff.symbol(name)
            section, = [s for s in sections if s["section"] == sym.section]
            self.assertEqual(section["size"], self.coff.sections[sym.section].size)
            self.assertEqual(section["va"] + sym.value, anchor)
        self.assertEqual(verify_owner(self.flip(self.other, 0), self.row, self.trusted), result)
        self.assertEqual(verify_owner(self.obj, self.scalar, self.trusted)["status"], "none")

    def test_missing_and_conflicting_bindings(self):
        for name in ("??3@YAXPAX@Z", "___CxxFrameHandler3", "@__security_check_cookie@4"):
            trusted = self.trusted.copy()
            va = trusted.pop(name)
            with self.subTest(missing=name):
                self.reject(self.obj, self.row, trusted)
            with self.subTest(conflict=name):
                self.reject(self.obj, self.row, {**trusted, name: va + 1})

    def test_handler_needs_its_own_safeseh_registration(self):
        # None of the matched sections changes when the linker registration
        # is redirected to an otherwise valid function in the same object.
        index = self.coff.symbol(self.handler).index
        section, = [s for s in self.coff.sections.values()
                    if s.name == ".sxdata" and (index,) in struct.iter_unpack("<I", s.data)]
        position = list(struct.iter_unpack("<I", section.data)).index((index,))
        data, = struct.unpack_from("<I", self.obj, 20 + 40 * (section.index - 1) + 20)
        obj = bytearray(self.obj)
        struct.pack_into("<I", obj, data + 4 * position, self.coff.symbol(self.row["symbol"]).index)
        self.reject(bytes(obj), self.row, self.trusted)

    def test_cleanup_relocation_cannot_retarget_by_addend(self):
        # A compensating addend preserves every relocated byte even though
        # the object no longer names the delete function as its target.
        handler = self.coff.symbol(self.handler)
        code = self.coff.sections[handler.section]
        index, rel = next((i, r) for i, r in enumerate(code.relocations)
                          if r.offset < handler.value and r.symbol.name == "??3@YAXPAX@Z")
        data, table = struct.unpack_from("<II", self.obj, self.header(self.handler) + 20)
        other = self.coff.symbol("@__security_check_cookie@4")
        for symbol, address in ((other, self.trusted[other.name]),
                                (handler, self.row["bindings"][self.handler])):
            obj = bytearray(self.obj)
            delta = self.trusted[rel.symbol.name] - address
            struct.pack_into("<I", obj, data + rel.offset, delta & 0xFFFFFFFF)
            struct.pack_into("<I", obj, table + 10 * index + 4, symbol.index)
            self.reject(bytes(obj), self.row, self.trusted)

    def test_preapplied_cleanup_target_is_not_a_relocation(self):
        handler = self.coff.symbol(self.handler)
        code = self.coff.sections[handler.section]
        rel = code.relocations[0]
        self.assertEqual(rel.symbol.name, "??3@YAXPAX@Z")
        base = self.row["bindings"][self.handler] - handler.value
        header = self.header(self.handler)
        data, table = struct.unpack_from("<II", self.obj, header + 20)
        symbols, = struct.unpack_from("<I", self.obj, 8)
        decl, = [s for s in code.symbols if s.name == code.name]
        obj = bytearray(self.obj)
        count = len(code.relocations) - 1
        struct.pack_into("<I", obj, header + 24, table + 10)
        struct.pack_into("<H", obj, header + 32, count)
        struct.pack_into("<H", obj, symbols + (decl.index + 1) * 18 + 4, count)
        obj[data + rel.offset:data + rel.offset + 4] = leaf.original(base + rel.offset, 4)
        self.reject(bytes(obj), self.row, self.trusted)

    def test_batch_requires_verified_archive_and_object(self):
        rows = {int(r["va"], 0): r for r in (self.row, self.scalar)}
        objects = {self.row["source"]: self.obj}
        with patch("verify_eh.archive_helpers", return_value={}):
            self.assertEqual(verify_all(rows, objects)["sections"], [])
        self.assertEqual(verify_all(rows, {}, self.trusted)["sections"], [])
        result = verify_all(rows, objects)
        self.assertEqual(len(result["sections"]), 2)
        self.assertEqual(result["code_bytes"] + result["data_bytes"],
                         sum(s["size"] for s in result["sections"]))

    def test_runtime_calls_require_external_functions(self):
        table, = struct.unpack_from("<I", self.obj, 8)
        data = next(s.index for s in self.coff.sections.values() if s.name == ".rdata")
        for name in ("___CxxFrameHandler3", "@__security_check_cookie@4", "??3@YAXPAX@Z"):
            record = table + 18 * self.coff.symbol(name).index
            for offset, fmt, value in (
                (8, "I", 4), (12, "h", -1), (12, "h", data), (14, "H", 0), (16, "B", 3)
            ):
                raw = bytearray(self.obj)
                struct.pack_into("<" + fmt, raw, record + offset, value)
                self.reject(bytes(raw), self.row, self.trusted)

    def test_anonymous_cleanup_must_be_local(self):
        helper = "??3@YAXPAX@Z"
        anonymous = "?d@?A0x1234@"
        self.assertEqual(len(helper), len(anonymous))
        raw = self.obj.replace(helper.encode(), anonymous.encode())
        trusted = {**self.trusted, anonymous: self.trusted[helper]}
        result = verify_owner(raw, self.row, trusted)
        self.assertEqual(result["reason"], "undefined anonymous helper")

    def test_full_section_fidelity(self):
        for name in (self.row["symbol"], self.handler, self.info):
            sym = self.coff.symbol(name)
            for offset in (0, self.coff.sections[sym.section].size - 1):
                with self.subTest(name=name, offset=offset):
                    self.reject(self.flip(name, offset), self.row, self.trusted)
        self.reject(self.obj, dict(self.row, size=self.row["size"] - 1), self.trusted)

    def test_truncated_eh_sections(self):
        for name in (self.handler, self.info):
            with self.subTest(name=name):
                copy = bytearray(self.obj)
                # Leave the parent intact, but only one byte of the child file-backed.
                struct.pack_into("<I", copy, self.header(name) + 20, len(copy) - 1)
                self.reject(bytes(copy), self.row, self.trusted)

    def test_ambiguous_and_foreign_handler(self):
        table, = struct.unpack_from("<I", self.obj, 8)
        first = table + 18 * self.coff.symbol(self.handler).index
        other = table + 18 * self.coff.symbol(self.other).index
        copy = bytearray(self.obj)
        copy[other:other+8] = self.obj[first:first+8]
        self.reject(bytes(copy), self.row, self.trusted)

        # Redirect the owner's handler relocation to the sibling's COFF symbol.
        parent = self.coff.sections[self.coff.symbol(self.row["symbol"]).section]
        reloc, = struct.unpack_from("<I", self.obj, self.header(self.row["symbol"]) + 24)
        index, = [i for i, r in enumerate(parent.relocations) if r.symbol.name == self.handler]
        copy = bytearray(self.obj)
        struct.pack_into("<I", copy, reloc + 10 * index + 4, self.coff.symbol(self.other).index)
        bindings = dict(self.row["bindings"])
        bindings[self.other] = bindings.pop(self.handler)
        self.reject(bytes(copy), dict(self.row, bindings=bindings), self.trusted)


if __name__ == "__main__":
    unittest.main()
