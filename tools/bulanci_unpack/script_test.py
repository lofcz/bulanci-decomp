from pathlib import Path
import re
import struct
import unittest

import bulanci_unpack as unpack


def function(value):
    return struct.pack("<BBBi", 0, 17, 0, value)


class ScriptTest(unittest.TestCase):
    def test_mnemonics_follow_each_native_dispatch_table(self):
        source = Path(__file__).resolve().parents[2] / "src/bulanci"

        def table(name):
            text = (source / f"{name}.cpp").read_text(encoding="utf-8")
            entries = text.split("Opcodes[] = {", 1)[1].split("};", 1)[0]
            return re.findall(r"::(?:Op)?(\w+)", entries)

        base = table("CDSScript")
        for kind, subclass in (("level_script", "CLevelScript"),
                               ("help_script", "CHelpScript"),
                               ("history_script", "CHistoryScript")):
            with self.subTest(kind=kind):
                expected = dict(enumerate(base + table(subclass)))
                actual = {index: name for index, (name, _) in unpack._SCRIPT_OPCODES[kind].items()}
                self.assertEqual(actual, expected)

    def test_animation_has_playback_flags_and_sequence_ids(self):
        position = struct.pack("<BiBi", 0, -12, 0, 40)
        animation = bytes([45]) + position + struct.pack("<BBii", 3, 2, 65750, 65751)
        code = bytes([0, 59]) + animation + bytes([17, 16, 15])
        output = unpack._disassemble_script(code, [0])
        self.assertIn("ShowView(CreateAnim(IntConst(-12), IntConst(40), flags=3, tracks=[65750, 65751]))", output)
        self.assertIn("Return(GetArg(ArgCount()))", output)

    def test_page_colors_and_last_opcode_have_distinct_operands(self):
        arg = struct.pack("<Bi", 0, 7)
        prefix = bytes([0, 48, 3, 1, 2]) + arg + bytes([15, 17, 52])
        help_page = unpack._disassemble_script(prefix + arg * 4, [0], "help_script")
        history = prefix + arg * 2 + struct.pack("<i", 65742) + arg * 2
        history_page = unpack._disassemble_script(history, [0], "history_script")
        for output in (help_page, history_page):
            self.assertIn("SetTextColors(GetLocalVar(1), count=2, [IntConst(7), ArgCount()])", output)
        self.assertIn("Return(CreateButton(IntConst(7), IntConst(7), IntConst(7), IntConst(7)))", help_page)
        self.assertIn("Return(CreateMovieView(IntConst(7), IntConst(7), 65742, IntConst(7), IntConst(7)))", history_page)

    def test_first_export_uses_the_script_class(self):
        for kind, signature in (("level_script", "Describe(language)"),
                                ("help_script", "BuildPage(argument)"),
                                ("history_script", "BuildPage(argument)")):
            with self.subTest(kind=kind):
                output = unpack._disassemble_script(function(3), [0], kind)
                self.assertIn(f"export#0 @ 0x0000  ; {signature}", output)
                self.assertIn("Return(IntConst(3))", output)

    def test_event_names_follow_export_indices_when_functions_are_out_of_order(self):
        code = b"".join(function(index) for index in reversed(range(6)))
        exports = [len(function(0)) * (5 - index) for index in range(6)]
        output = unpack._disassemble_script(code, exports)
        functions = output.split("fn export#")[1:]
        self.assertEqual(len(functions), 6)
        for index, body in enumerate(functions):
            self.assertTrue(body.startswith(f"{index} @ {exports[index]:#06x}"))
            self.assertIn(f"Return(IntConst({index}))", body)
            self.assertEqual(body.count("Return("), 1)
        self.assertIn("Hit(victim, attacker, direction)", functions[4])
        self.assertIn("HitSuccess(attacker, victim)", functions[5])


if __name__ == "__main__":
    unittest.main()
