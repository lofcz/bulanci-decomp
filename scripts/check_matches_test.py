"""Static source review remains separate from the byte comparison."""
from pathlib import Path
import tempfile
import unittest

import source_index
from check_matches import review_body, review_source


class SourceSubsetTest(unittest.TestCase):
    def test_registration_emits_each_definition_once(self):
        source = source_index.ROOT / "src/bulanci/CShot.cpp"
        getter, factory, registration, link = 0x4170E0, 0x418F70, 0x47BC90, 0x47BCC0
        bodies = source_index.bodies(source)
        invocation, = bodies[registration]
        self.assertEqual(bodies[getter], [invocation])
        self.assertEqual(bodies[factory], [invocation])
        expanded = source_index.expand_registration(invocation)
        self.assertIn("CShot::CreateObject()", expanded)
        self.assertIn("CShot::GetObjectClassTable()", expanded)
        self.assertIn("&CGameView::classInfo", expanded)
        interface, = bodies[link]
        self.assertIn("CastClassInterface<CShot, IDSUpdated>", source_index.expand_registration(interface))
        combined = source_index.subset(source, [getter, factory, registration, link])
        self.assertEqual(combined.count(invocation), 1)
        self.assertEqual(combined.count(interface), 1)
        self.assertNotIn(invocation, source_index.subset(source, [0x417B30, 0x417BD0]))

    def test_indented_control_flow_is_not_a_free_function(self):
        body = "    if (enabled) {\n        Submit();\n    }\n"
        self.assertEqual(list(source_index.method_spans(body)), [])

    def test_interface_registration_supplies_both_the_getter_and_descriptor(self):
        source = source_index.ROOT / "src/bulanci/CDSVideoPlayer.cpp"
        getter, descriptor = 0x428DA0, 0x47D7B0
        bodies = source_index.bodies(source)
        invocation, = bodies[descriptor]
        self.assertEqual(bodies[getter], [invocation])
        expanded = source_index.expand_registration(invocation)
        self.assertIn("IDSVideoSource::GetInterfaceTypeInfo()", expanded)
        self.assertIn("IDSVideoSource::interfaceInfo(InterfaceId)", expanded)
        self.assertEqual(source_index.subset(source, [getter, descriptor]).count(invocation), 1)

    def test_free_functions_have_source_bodies(self):
        cases = (
            ("CBulanci", 0x402680, 'extern "C" int __stdcall WinMain('),
            ("CControls", 0x404E80, "void DrawFrame("),
            ("CDSJpegImage", 0x431A70, 'extern "C" void jinit_memory_mgr('),
        )
        for unit, address, signature in cases:
            with self.subTest(unit=unit):
                path = source_index.ROOT / "src/bulanci" / (unit + ".cpp")
                body, = source_index.bodies(path)[address]
                self.assertTrue(body.startswith(signature))
                self.assertTrue(body.endswith("}"))

    def test_multiline_condition_does_not_define_its_callee(self):
        source = """void Arena::Respawn() {
    if (active &&
        Random::Below(limit) == 0) {
        Spawn();
    }
}

int Random::Below(int limit) {
    return Roll(limit);
}
"""
        with tempfile.TemporaryDirectory() as work:
            path = Path(work) / "Arena.cpp"
            path.write_text(source)
            text, definitions = source_index.definitions(path)
        self.assertEqual(len(definitions["Random::Below"]), 1)
        first, last = definitions["Random::Below"][0]
        self.assertEqual(text[first:last], source.split("\n\n")[1].rstrip())

    def test_actor_subset_retains_header_owned_collision_helpers(self):
        actor = source_index.ROOT / "src/bulanci/CBulanek.cpp"
        selected = source_index.subset(actor, [0x404730, 0x418300])
        self.assertIn('#include "CBulanek.h"', selected)
        self.assertIn("CGaming::SpatialQuery(", selected)
        self.assertIn("previous.Overlaps(", selected)
        self.assertNotIn("CDSRect::Overlaps(", selected)

    def test_selecting_header_methods_keeps_their_includes_and_instantiations(self):
        cases = (
            ("CDSQueueStream", [0x428960], '#include "CDSStreams.h"'),
            ("CLevelGuidList", [0x413410, 0x4144C0, 0x4146B0], "template void CDSArray<CDsString>::Resize"),
            ("CLevelScript", [0x408F10, 0x408F30], '#include "CDSClassRegistry.h"'),
            ("CDsString", [0x401340, 0x401D00, 0x4045D0], '#include "CDsString.h"'),
        )
        for unit, addresses, dependency in cases:
            with self.subTest(unit=unit):
                path = source_index.ROOT / "src/bulanci" / (unit + ".cpp")
                selected = source_index.subset(path, addresses)
                self.assertEqual(selected.count(dependency), 1)
                self.assertEqual(selected, source_index.prefix(path))


class ReviewTest(unittest.TestCase):
    def test_game_sources_have_no_comments_or_decompiler_placeholders(self):
        root = source_index.ROOT
        files = [path for folder in ("src/bulanci", "include") for path in (root / folder).rglob("*")
                 if path.suffix.lower() in {".c", ".cpp", ".h", ".hpp", ".inc", ".inl"}]
        self.assertTrue(files)
        for path in files:
            relative = path.relative_to(root).as_posix()
            with self.subTest(source=relative):
                text = path.read_text()
                comments = [t.start() for t in source_index.TOKENS.finditer(text) if t[0].startswith("/")]
                self.assertEqual(comments, [])
                review_source(relative, text)

    def test_address_names_are_rejected_only_in_code(self):
        path = "src/bulanci/CGame.cpp"
        review_source(path, 'const char* text = "DAT_00401230";')
        for identifier in ("DAT_00401230", "FUN_00401230", "LAB_00401230", "sub_401230",
                           "dword_4B7310", "field_0x14", "unknown_18", "local_1c"):
            with self.subTest(identifier=identifier), self.assertRaisesRegex(ValueError, "source review"):
                review_source(path, f"int {identifier};")

    def test_generic_placeholders_do_not_mask_unidentified_data(self):
        path = "include/bulanci/DirectPlay.h"
        review_source(path, 'IUnknown* owner; HRESULT result = DPERR_UNKNOWNAPPLICATION;')
        review_source(path, 'const char* reason = "unknown";')
        for name in ("unknown", "Unknown", "UNKNOWN", "unk12", "unknown0x1C",
                     "field14", "param2", "local_0x40", "unk_4B7310"):
            with self.subTest(name=name), self.assertRaisesRegex(ValueError, "source review"):
                review_source(path, f"int {name};")

    def test_entire_source_is_checked_including_helpers_and_headers(self):
        for path in ("src/bulanci/CGame.cpp", "include/bulanci/CGame.h"):
            review_source(path, 'const char* description = "volatile __asm";')
            for code in ("void Helper() { __asm { nop } }", "volatile int forced;",
                         "#define READ(value) _ReadWriteBarrier()", "#pragma optimize"):
                with self.subTest(path=path, code=code), self.assertRaises(ValueError):
                    review_source(path, code)

    def test_image_whitelist_is_scoped_to_the_reviewed_definitions(self):
        path = "src/bulanci/CDSFlxFile.cpp"
        body = 'void CDSFlxFile::DecodeRleColor() { __asm { lodsb } }'
        review_source(path, body)
        with self.assertRaisesRegex(ValueError, "source review"):
            review_source(path, body + "\nvoid CDSFlxFile::Other() { __asm { lodsb } }")
        with self.assertRaisesRegex(ValueError, "source review"):
            review_source("src/bulanci/CDSImage.cpp", "void Extra() { __asm { nop } }")

    def test_x86_requires_an_entire_reviewed_image_function(self):
        unit = "src/bulanci/CDSFlxFile.cpp"
        body = "__asm { lodsb }"
        review_body(unit, 0x432740, 56, body)
        for source, va, size in ((unit, 0x432740, 55), (unit, 0x432741, 55),
                                 ("src/bulanci/CGame.cpp", 0x432740, 56),
                                 ("src/bulanci/CDSJpegImage.cpp", 0x479a90, 40)):
            with self.assertRaisesRegex(ValueError, "source review"):
                review_body(source, va, size, body)

    def test_reviewed_x86_cannot_hide_other_disallowed_constructs(self):
        for extra in ("_emit 0x90", "__emit 0x90", "volatile int x", "STUB_BODY()",
                      "__declspec(naked)", "#pragma optimize"):
            with self.assertRaisesRegex(ValueError, "source review"):
                review_body("src/bulanci/CDSFlxFile.cpp", 0x432740, 56,
                            "__asm { lodsb } " + extra)


if __name__ == "__main__":
    unittest.main()
