from contextlib import redirect_stdout
import io
from pathlib import Path
import re
import struct
import tempfile
import unittest
from unittest.mock import patch
import zlib

import asm_to_luau as compiler

unpack = compiler.unpack


def resource(code, *exports):
    header = struct.pack("<iii", len(code), len(exports), 3)
    return header + code + struct.pack(f"<{len(exports)}i", *exports)


def eap(key, script):
    payload = struct.pack("<iiIIIqII", 1, 0, unpack.CLASS_STREAM_RESOURCE_INFO, key,
                          unpack.CLASS_SCRIPT, 0, len(script), unpack.CLASS_SCRIPT) + script
    chunk = zlib.compress(payload)
    end = 12 + len(chunk)
    directory = zlib.compress(struct.pack("<qq", 12, end))
    header = struct.pack("<Iq", unpack.CONTAINER_MAGIC, end)
    return header + chunk + struct.pack("<qi", len(payload), len(directory)) + directory


def return_int(value):
    return struct.pack("<BBBi", 0, 17, 0, value)


class LuauGeneration(unittest.TestCase):
    def test_opcode_tables_match_cpp_dispatch_order(self):
        for owner, table in (
            ("CDSScript", unpack._BASE_OPCODES),
            ("CLevelScript", unpack._LEVELSCRIPT_EXT_OPCODES),
            ("CHelpScript", unpack._HELPSCRIPT_EXT_OPCODES),
            ("CHistoryScript", unpack._HISTORYSCRIPT_EXT_OPCODES),
        ):
            with self.subTest(owner=owner):
                source = (compiler.REPO / "src/bulanci" / f"{owner}.cpp").read_text()
                entries = source.split("Opcodes[] = {", 1)[1].split("};", 1)[0]
                cpp = re.findall(r"::(?:Op)?(\w+)", entries)
                first = 0 if owner == "CDSScript" else len(unpack._BASE_OPCODES)
                self.assertEqual(list(table), list(range(first, first + len(cpp))))
                self.assertEqual([name for name, _ in table.values()], cpp)

    def test_shared_export_offsets_and_nested_calls(self):
        code = struct.pack("<BBBiB", 0, 17, 14, 8, 0) + return_int(37)
        output = compiler.transpile_resource(resource(code, 0, 8, 8))
        self.assertIn("function Describe(language)\n    return Initialize()", output)
        self.assertIn("function Initialize()\n    return 37", output)
        self.assertIn("function Shutdown()\n    return 37", output)
        page = compiler.transpile_resource(resource(return_int(1), 0), "help_script")
        self.assertIn("function BuildPage(language)", page)

    def test_strings_animation_and_integer_operations(self):
        output = compiler.transpile_asm(r"""
fn export#0 @ 0x0:
  ; varCount=1
    @0x1  SetGlobalVar(0, StrConst("Příběh; \"A\"\u001f"))
    @0x2  InsertView(CreateAnim(IntConst(1), IntConst(2), flags=7, tracks=[31, 32]))
    @0x3  SetGlobalVar(1, SetLocalVar(0, Div(IntConst(-7), IntConst(2))))
    @0x4  Return(Clamp(IntConst(10), IntConst(-2), GetLocalVar(0)))
""")
        self.assertIn(r'engine.set_global(0, "Příběh; \"A\"\031")', output)
        self.assertIn("engine.insert_view(engine.create_anim(1, 2, 7, {31, 32}))", output)
        self.assertIn("math.modf(dividend / divisor)", output)
        self.assertIn("local0 = divide(-7, 2) return local0", output)
        self.assertIn("return clamp(10, -2, local0)", output)

    def test_signed_arithmetic_and_negative_literals(self):
        output = compiler.transpile_asm("""
fn export#0 @ 0x0:
    @0x1 SetGlobalVar(0, Add(IntConst(2147483647), IntConst(1)))
    @0x2 SetGlobalVar(1, Sub(IntConst(-2147483648), IntConst(1)))
    @0x3 SetGlobalVar(2, Negate(IntConst(-2147483648)))
    @0x4 Return(Mul(IntConst(2147483647), IntConst(2147483647)))
""")
        self.assertIn("signed(2147483647 + 1)", output)
        self.assertIn("signed(-2147483648 - 1)", output)
        self.assertIn("signed(-(-2147483648))", output)
        self.assertIn("return multiply(2147483647, 2147483647)", output)

    def test_switch_uses_first_match_select_uses_last_value(self):
        output = compiler.transpile_asm("""
fn export#0 @ 0x0:
    @0x1  Switch(GetLocalVar(0); 1=>0x3, 1=>0x4)
    @0x2  Return(Select(GetLocalVar(0); 5=>0x1, 5=>0x2))
    @0x3  Return(IntConst(42))
    @0x4  Return(IntConst(99))
""")
        self.assertIn("if language == 1 then", output)
        self.assertIn("return 42", output)
        self.assertNotIn("return 99", output)
        self.assertIn("({[5] = 2})[language] or -1", output)

    def test_invalid_bytecode_does_not_create_return_stubs(self):
        for raw in [b"", resource(b"\0", 0), resource(b"\0\xff", 0),
                    resource(b"\0\x11", 0), resource(return_int(4), 7)]:
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                compiler.transpile_resource(raw)
        for command in ["Call(export#2)", "Call(fn@0xff)", "MissingOpcode()", "Goto(33)"]:
            with self.subTest(command=command), self.assertRaises(ValueError):
                compiler.transpile_asm(f"fn export#0 @ 0x0:\n    @0x1 {command}\n    @0x2 Return(1)")

    def test_stale_disassemblies_and_overlapping_map_keys(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            name = "res_0000100004_2026_Script"
            for index, folder in enumerate(("overlay", "alpha", "beta")):
                path = root / folder
                path.mkdir()
                (path / f"{name}.bin").write_bytes(resource(return_int(index), 0))
                asm = path / f"{name}.script.asm"
                asm.write_text("fn export#0 @ 0x0  ; GetInfo(language)\n    @0x1 Return(99)")
                self.assertIn(f"return {index}", compiler.compile_script(asm))
            out = root / "assets"
            with redirect_stdout(io.StringIO()):
                self.assertEqual(compiler.batch(out, root=root), 0)
            self.assertIn("return 1", (out / f"{name}.lua").read_text())
            self.assertIn("return 2", (out / "beta" / f"{name}.lua").read_text())
            self.assertEqual(len(list(out.rglob("*.lua"))), 2)
            with patch.object(compiler, "STOCK_DIR", root / "authored"):
                with self.assertRaises(ValueError):
                    compiler._write(compiler.STOCK_DIR / "original.luau", "return 99")

    def test_selects_only_the_requested_script(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "level.eap"
            path.write_bytes(eap(100004, resource(return_int(37), 0)))
            self.assertIn("return 37", compiler.compile_script(path, 100004))
            with self.assertRaisesRegex(ValueError, "ID 100005"):
                compiler.compile_script(path, 100005)
            with self.assertRaisesRegex(ValueError, "--resource"):
                compiler.compile_script(path.with_suffix(".bin"), 100004)

    def test_map_failure_is_reported_without_skipping_later_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "bad.eap").write_bytes(b"bad")
            (root / "good.EAP").write_bytes(eap(100004, resource(return_int(73), 0)))
            log = io.StringIO()
            with redirect_stdout(log):
                self.assertEqual(compiler.compile_maps(root, root / "out"), 1)
            self.assertIn("bad.eap failed:", log.getvalue())
            self.assertIn("return 73", (root / "out/good/100004.luau").read_text())

    def test_portal_routes_retain_zone_defaults_and_random_exit_order(self):
        source = """
fn @ 0x0010:
    @0x0011 IfEqual(TeleportPlayerTo(GetLocalVar(0), GetLocalVar(1), GetLocalVar(2), IntConst(0)), IntConst(0), 0x13)
    @0x0012 Return(IntConst(1))
    @0x0013 Return(IntConst(0))
fn @ 0x0020:
    ; varCount=2
    @0x0021 SetLocalVar(0, Rand(IntConst(0), IntConst(1)))
    @0x0022 SetLocalVar(1, GetLocalVar(0))
    @0x0023 Switch(GetLocalVar(1); 1=>0x26, 0=>0x24)
    @0x0024 IfEqual(Call(fn@0x0010, GetLocalVar(2), IntConst(-12), IntConst(50)), IntConst(1), 0x30)
    @0x0025 Goto(0x28)
    @0x0026 IfEqual(Call(fn@0x0010, GetLocalVar(2), IntConst(89), IntConst(10)), IntConst(1), 0x30)
    @0x0027 Goto(0x28)
    @0x0028 SetLocalVar(1, Add(GetLocalVar(1), IntConst(1)))
    @0x0029 IfNotEqual(GetLocalVar(1), IntConst(2), 0x2b)
    @0x002a SetLocalVar(1, IntConst(0))
    @0x002b IfNotEqual(GetLocalVar(1), GetLocalVar(0), 0x23)
    @0x002c Return(IntConst(0))
    @0x0030 Return(IntConst(1))
fn export#7 @ 0x0040:
    @0x0041 Switch(GetLocalVar(0); 9=>0x44, 5=>0x42)
    @0x0042 Call(fn@0x0020, GetLocalVar(1))
    @0x0043 Goto(0x46)
    @0x0044 Call(fn@0x0010, GetLocalVar(1), IntConst(8), IntConst(75))
    @0x0045 Goto(0x46)
    @0x0046 Return(IntConst(0))
"""
        result = compiler.transpile_asm(source)
        self.assertIn("local function tryTeleport(actorSlot, x, y)", result)
        self.assertIn("[5] = {{x = -12, y = 50}, {x = 89, y = 10}}", result)
        self.assertIn("[9] = {{x = 8, y = 75}}", result)
        self.assertIn("portalExits[zoneId] or portalExits[5]", result)
        self.assertIn("if #exits == 1 then 0 else engine.rand(0, #exits - 1)", result)
        self.assertIn("exits[(first + offset) % #exits + 1]", result)
        self.assertNotIn("fn_0x", result)
        self.assertNotIn("while true", result)

        dynamic = source.replace("IntConst(-12)", "Rand(IntConst(-12), IntConst(24))")
        fallback = compiler.transpile_asm(dynamic)
        self.assertNotIn("portalExits", fallback)
        self.assertIn("while true do", fallback)
        self.assertIn("fn_0x0010(arg0, engine.rand(-12, 24), 50)", fallback)
        self.assertIn("signed(local1 + 1)", fallback)

        shared = source + """
fn export#6 @ 0x0050:
    @0x0051 Return(Call(fn@0x0020, GetLocalVar(0)))
"""
        self.assertIn("return fn_0x0020(index)", compiler.transpile_asm(shared))

    def test_stream_field_roles_follow_reads_and_teleport_arguments(self):
        source = """
fn export#1 @ 0x0050:
    @0x0051 SetCommStrm(GetGlobalVar(53))
    @0x0052 SetInsertMode(IntConst(2))
    @0x0053 InsertView(CreateObstacle(0, 0, 1, 1))
    @0x0054 InsertView(CreateObstacle(5, 6, 8, 2))
    @0x0055 InsertView(CreateObstacle(5, 6, 8, 2))
    @0x0056 Return(IntConst(0))
fn export#9 @ 0x0060:
    ; varCount=4
    @0x0061 SetLocalVar(2, StrmRead(GetLocalVar(4), IntConst(1)))
    @0x0062 IfNotEqual(GetLocalVar(2), IntConst(1), 0x67)
    @0x0063 SetLocalVar(1, StrmRead(GetLocalVar(4), IntConst(1)))
    @0x0064 SetLocalVar(0, StrmRead(GetLocalVar(4), IntConst(4)))
    @0x0065 SetLocalVar(3, StrmRead(GetLocalVar(4), IntConst(4)))
    @0x0066 TeleportPlayerTo(GetLocalVar(1), GetLocalVar(0), GetLocalVar(3), IntConst(1))
    @0x0067 Return(IntConst(0))
fn export#6 @ 0x0070:
    @0x0071 Return(IntConst(0))
fn export#8 @ 0x0080:
    @0x0081 Return(IntConst(0))
"""
        result = compiler.transpile_asm(source)
        self.assertIn("local NETWORK_STREAM = 53", result)
        self.assertIn("engine.set_comm_strm(engine.get_global(NETWORK_STREAM))", result)
        self.assertIn("engine.set_insert_mode(FOREGROUND)", result)
        self.assertIn("local function block(left, top, right, bottom)", result)
        self.assertEqual(result.count("block(5, 6, 8, 2)"), 2)
        self.assertIn("local message = engine.strm_read(stream, 1)", result)
        self.assertIn("local actorSlot = engine.strm_read(stream, 1)", result)
        self.assertIn("local x = engine.strm_read(stream, 4)", result)
        self.assertIn("local y = engine.strm_read(stream, 4)", result)
        self.assertIn("engine.teleport_player_to(actorSlot, x, y, 1)", result)
        self.assertIn("Timer = ignore", result)
        self.assertIn("LeaveZone = ignore", result)

    def test_local_initialization_does_not_cross_branches_or_ordered_effects(self):
        result = compiler.transpile_asm("""
fn export#6 @ 0x0000:
    ; varCount=2
    @0x0001 SetLocalVar(1, Add(GetLocalVar(1), Rand(IntConst(-2), IntConst(2))))
    @0x0002 IfEqual(GetLocalVar(2), IntConst(0), 0x04)
    @0x0003 SetLocalVar(0, Rand(IntConst(1), IntConst(5)))
    @0x0004 Return(Sub(GetLocalVar(0), GetLocalVar(1)))
""")
        self.assertIn("local local0, local1 = 0, 0", result)
        self.assertIn("local1 = signed(local1 + engine.rand(-2, 2))", result)
        self.assertIn("        local0 = engine.rand(1, 5)", result)
        self.assertIn("return signed(local0 - local1)", result)


if __name__ == "__main__":
    unittest.main()
