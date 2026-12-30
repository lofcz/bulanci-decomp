from pathlib import Path
import re
import struct
import unittest

import bulanci_unpack as unpack


def return_value(value):
    return struct.pack("<BBi", 17, 0, value)


def function(value):
    return bytes([0]) + return_value(value)


def call(target):
    return struct.pack("<BiBB", 14, target, 1, 15)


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

    def test_branching_export_stops_before_another_exports_helper(self):
        first = bytes([0, 18, 15, 15]) + struct.pack("<i", 14)
        first += return_value(1) + return_value(2)
        helper = function(3)
        second = bytes([0]) + call(len(first)) + return_value(4)
        output = unpack._disassemble_script(first + helper + second, [0, len(first) + len(helper)])
        addresses = re.findall(r"^    @(0x[0-9a-f]+)", output, re.M)
        self.assertEqual([int(a, 16) for a in addresses], [1, 8, 14, 28, 35, 21])
        self.assertEqual(output.count("Return(IntConst(3))"), 1)
        self.assertIn("Call(fn@0x14, ArgCount())", output)

    def test_nested_helpers_are_listed_in_address_order(self):
        entry = bytes([0]) + call(21) + return_value(1)
        earlier = function(2)
        later = bytes([0]) + call(len(entry)) + return_value(3)
        output = unpack._disassemble_script(entry + earlier + later, [0])
        self.assertEqual(re.findall(r"^fn @ (0x[0-9a-f]+)", output, re.M), ["0x000e", "0x0015"])

    def test_nested_switch_and_goto_loop_skip_unreachable_commands(self):
        switch = bytes([0, 11, 0, 24, 15, 1]) + struct.pack("<ii", 2, 26)
        code = switch + return_value(1) + return_value(2) + struct.pack("<Bi", 13, 1)
        output = unpack._disassemble_script(code + return_value(3), [0])
        self.assertEqual(re.findall(r"^    @(0x[0-9a-f]+)", output, re.M), ["0x0001", "0x000e", "0x001a"])
        self.assertIn("Goto(1)", output)

    def test_select_values_do_not_create_branch_targets(self):
        select = bytes([0, 25, 15, 1]) + struct.pack("<ii", 2, 18)
        output = unpack._disassemble_script(select + return_value(1) + return_value(2), [0])
        self.assertIn("Select(ArgCount(); 2=>0x12)", output)
        self.assertIn("Return(IntConst(1))", output)
        self.assertNotIn("Return(IntConst(2))", output)

    def test_helpers_without_an_export_table_and_recursion_stop_at_returns(self):
        entry = bytes([0]) + call(14) + return_value(1)
        helper = bytes([0]) + call(0) + return_value(2)
        output = unpack._disassemble_script(entry + helper, [])
        self.assertEqual(output.count("fn @ "), 1)
        self.assertIn("fn @ 0x000e", output)
        self.assertEqual(output.count("Return(IntConst(1))"), 1)
        self.assertEqual(output.count("Return(IntConst(2))"), 1)

    def test_a_long_sequence_of_statements_is_bounded_by_the_code(self):
        count = 9000
        code = bytes([0]) + bytes([15]) * count + return_value(17)
        output = unpack._disassemble_script(code, [0])
        self.assertEqual(output.count("ArgCount()"), count)
        self.assertIn("Return(IntConst(17))", output)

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
                                ("help_script", "BuildPage(language)"),
                                ("history_script", "BuildPage(language)")):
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
