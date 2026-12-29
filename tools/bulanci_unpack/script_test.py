import struct
import unittest

import bulanci_unpack as unpack


def function(value):
    return struct.pack("<BBBi", 0, 17, 0, value)


class ScriptTest(unittest.TestCase):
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
