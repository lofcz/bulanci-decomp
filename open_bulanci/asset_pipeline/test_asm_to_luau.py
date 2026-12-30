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
    def test_description_fields_are_scoped_to_the_level_descriptor(self):
        source = """
fn export#0 @ 0x0:
    @0x1 SetGlobalVar(1, IntConst(3))
    @0x2 SetGlobalVar(2, StrConst("FD2F6985-A487-4577-833B-91A797607F74"))
    @0x3 IfEqual(GetLocalVar(0), IntConst(1), 0x6)
    @0x4 SetGlobalVar(0, StrConst("Island"))
    @0x5 Return(IntConst(0))
    @0x6 SetGlobalVar(0, StrConst("Ostrov"))
    @0x7 Return(IntConst(0))
fn export#1 @ 0x10:
    @0x11 Return(SetGlobalVar(1, GetGlobalVar(2)))
"""
        output = compiler.transpile_asm(source)
        self.assertIn("local TITLE, VERSION, GUID = 0, 1, 2", output)
        self.assertIn("local CZECH = 1", output)
        self.assertIn("engine.set_global(VERSION, 3)", output)
        self.assertIn('if language == CZECH then\n        engine.set_global(TITLE, "Ostrov")', output)
        self.assertIn("return engine.set_global(1, engine.get_global(2))", output)
        self.assertNotIn("TITLE", compiler.transpile_asm(source, "help_script"))
        incomplete = source.replace("SetGlobalVar(1, IntConst(3))", "SetGlobalVar(1, GetLocalVar(0))")
        self.assertNotIn("TITLE", compiler.transpile_asm(incomplete))
        reserved = source + "fn @ 0x20  ; TITLE(CZECH)\n    @0x21 Return(GetLocalVar(0))\n"
        output = compiler.transpile_asm(reserved)
        self.assertIn("local function TITLE(CZECH)", output)
        self.assertNotIn("local TITLE", output)
        self.assertNotIn("local CZECH", output)

    def test_editor_helpers_recover_zone_centers_and_entity_arguments(self):
        output = compiler.transpile_asm("""
fn @ 0x10:
    @0x11 Return(DefineTraceArea(GetLocalVar(0), Sub(GetLocalVar(1), IntConst(8)), Sub(GetLocalVar(2), IntConst(4)), Add(IntConst(8), GetLocalVar(1)), Add(GetLocalVar(2), IntConst(4)), GetLocalVar(3)))
fn @ 0x20:
    @0x21 Return(InsertOpponent(GetLocalVar(0), GetLocalVar(1), GetLocalVar(2), GetLocalVar(3)))
fn @ 0x30:
    @0x31 Return(CollectionRemove(GetLocalVar(0), GetLocalVar(1), GetLocalVar(2), GetLocalVar(3)))
fn @ 0x40:
    @0x41 ShowView(GetLocalVar(0))
    @0x42 Return(PlayAnim(GetLocalVar(0), GetLocalVar(1)))
""")
        self.assertIn("local function defineZone(zoneId, x, y, flags)", output)
        self.assertIn("signed(x - 8), signed(y - 4), signed(8 + x), signed(y + 4)", output)
        self.assertIn("local function spawnOpponent(color, hits, speedPercent, weapon)", output)
        self.assertIn("local function removeItems(collection, index, count, release)", output)
        self.assertIn("local function playAnimation(animation, looping)", output)

    def test_shared_local_roles_reach_helpers_without_leaking_reused_slots(self):
        source = """
fn export#9 @ 0x0:
  ; varCount=1
    @0x1 SetLocalVar(0, StrmRead(GetLocalVar(1), IntConst(1)))
    @0x2 SeekAnim(GetSlot(IntConst(8)), GetLocalVar(0))
    @0x4 Return(Call(fn@0x10, GetLocalVar(0), IntConst(4)))
fn @ 0x10:
    @0x11 IfEqual(GetLocalVar(0), GetLocalVar(1), 0x13)
    @0x12 Return(IntConst(0))
    @0x13 Return(PlaySlotSound(IntConst(1), IntConst(8)))
"""
        self.assertIn("local function playSound(frame, expectedFrame)", compiler.transpile_asm(source))
        reused = source.replace("@0x4", "@0x3 SetLocalVar(0, IntConst(2))\n    @0x4")
        self.assertIn("local function playSound(value, expectedValue)", compiler.transpile_asm(reused))
        mixed = source.replace("@0x4", "@0x3 Call(fn@0x10, GetLocalVar(1), IntConst(7))\n    @0x4")
        self.assertIn("local function playSound(value, expectedValue)", compiler.transpile_asm(mixed))

    def test_packet_selection_keeps_the_chosen_slot_and_field_size_distinct(self):
        source = """
fn @ 0x0:
  ; varCount=1
    @0x1 IfEqual(Rand(IntConst(0), IntConst(1)), IntConst(0), 0x5)
    @0x2 ShowView(GetSlot(GetLocalVar(1)))
    @0x3 SetLocalVar(0, GetLocalVar(1))
    @0x4 Goto(0x7)
    @0x5 ShowView(GetSlot(GetLocalVar(2)))
    @0x6 SetLocalVar(0, GetLocalVar(2))
    @0x7 Return(StrmWrite(GetLocalVar(3), GetLocalVar(0), GetLocalVar(4)))
"""
        output = compiler.transpile_asm(source)
        self.assertIn("local function writeMessage(slot, slot2, stream, byteCount)", output)
        self.assertIn("return engine.strm_write(stream, selectedSlot, byteCount)", output)
        mixed = source.replace("ShowView(GetSlot(GetLocalVar(2)))", "ResumeTimer(GetLocalVar(2))")
        self.assertNotIn("selectedSlot", compiler.transpile_asm(mixed))

    def test_helpers_follow_call_dependencies_and_argument_roles(self):
        source = """
fn export#4 @ 0x0000:
    @0x0001 Return(Call(fn@0x0010, GetLocalVar(0), GetLocalVar(1), GetLocalVar(2)))
fn @ 0x0010:
    @0x0011 PlaySlotSound(IntConst(1), GetLocalVar(0))
    @0x0012 Return(Call(fn@0x0020, IntConst(22), IntConst(34), GetLocalVar(2), GetLocalVar(1)))
fn @ 0x0020:
    @0x0021 Return(FireShot(GetLocalVar(0), GetLocalVar(1), GetLocalVar(2), GetLocalVar(3), IntConst(0)))
"""
        output = compiler.transpile_asm(source)
        shot = output.index("local function fireShot(x, y, direction, shooterSlot)")
        hit = output.index("local function handleHit(victim, attacker, direction)")
        self.assertLess(shot, hit)
        self.assertLess(hit, output.index("function Hit("))
        self.assertIn("return fireShot(22, 34, direction, attacker)", output)
        self.assertNotIn("fn_0x", output)

    def test_recursive_helpers_keep_their_lexical_bindings(self):
        output = compiler.transpile_asm("""
fn @ 0x0010  ; advance(frame)
    @0x0011 Return(Call(fn@0x0020, GetLocalVar(0)))
fn @ 0x0020  ; rewind(frame)
    @0x0021 Return(Call(fn@0x0010, GetLocalVar(0)))
""")
        self.assertIn("local advance, rewind", output)
        self.assertIn("function rewind(frame)", output)
        self.assertIn("return advance(frame)", output)

    def test_short_circuit_paths_share_the_action_and_keep_effect_order(self):
        source = """
fn export#9 @ 0x0:
    @0x1 IfEqual(IsServer(), IntConst(0), 0x4)
    @0x2 IfEqual(StrmRead(GetLocalVar(0), IntConst(1)), IntConst(0), 0x5)
    @0x4 ResumeTimer(IntConst(1))
    @0x5 Return(IntConst(0))
"""
        output = compiler.transpile_asm(source)
        self.assertIn("if engine.is_server() == 0 or engine.strm_read(stream, 1) ~= 0 then", output)
        self.assertEqual(output.count("engine.resume_timer("), 1)
        self.assertEqual(output.count("engine.strm_read("), 1)
        source = source.replace("0x4)", "0x5)")
        output = compiler.transpile_asm(source)
        self.assertIn("if engine.is_server() ~= 0 and engine.strm_read(stream, 1) ~= 0 then", output)
        self.assertEqual(output.count("engine.strm_read("), 1)

    def test_short_circuit_conditions_stop_at_intervening_statements(self):
        output = compiler.transpile_asm("""
fn export#6 @ 0x0:
    @0x1 IfNotEqual(Rand(IntConst(0), IntConst(2)), IntConst(0), 0x7)
    @0x2 IfLess(GetGlobalVar(6), IntConst(2), 0x7)
    @0x3 IfEqual(IsServer(), IntConst(0), 0x7)
    @0x4 SuspendTimer(GetLocalVar(0))
    @0x5 IfEqual(IsNet(), IntConst(0), 0x7)
    @0x6 ResumeTimer(GetLocalVar(0))
    @0x7 Return(IntConst(0))
""")
        self.assertIn(
            "if engine.rand(0, 2) == 0 and engine.get_global(6) >= 2 and engine.is_server() ~= 0 then",
            output,
        )
        self.assertEqual(output.count("engine.rand("), 1)
        self.assertLess(output.index("engine.suspend_timer"), output.index("engine.is_net()"))

    def test_grouped_cases_read_the_selector_once_and_share_only_constant_returns(self):
        source = """
fn export#9 @ 0x0000:
    @0x0001 Switch(StrmRead(GetLocalVar(0), IntConst(1)); 3=>0x04, 6=>0x06, 3=>0x08)
    @0x0002 Return(IntConst(0))
    @0x0004 ResumeTimer(IntConst(2))
    @0x0005 Return(IntConst(0))
    @0x0006 ResumeTimer(IntConst(2))
    @0x0007 Return(IntConst(0))
    @0x0008 Return(IntConst(33))
"""
        output = compiler.transpile_asm(source)
        self.assertIn("local message = engine.strm_read(stream, 1)", output)
        self.assertEqual(output.count("engine.strm_read"), 1)
        self.assertIn("if message == 3 or message == 6 then", output)
        self.assertEqual(output.count("engine.resume_timer"), 1)
        self.assertEqual(output.count("return 0"), 1)
        self.assertNotIn("return 33", output)
        different = source.replace("@0x0007 Return(IntConst(0))", "@0x0007 Return(IntConst(7))")
        self.assertIn("return 7", compiler.transpile_asm(different))

    def test_message_extraction_never_hoists_reads_or_random_draws(self):
        source = """
fn export#9 @ 0x0000:
    @0x0001 SetCommStrm(GetGlobalVar(4))
"""
        for i, payload in enumerate([
            "IntConst(1)", "IntConst(2)", "StrmRead(GetLocalVar(0), IntConst(1))",
            "Rand(IntConst(0), IntConst(1))"
        ]):
            start = i * 4 + 2
            source += f"""
    @{start:#x} StrmSetSize(GetGlobalVar(4), IntConst(0))
    @{start + 1:#x} StrmWrite(GetGlobalVar(4), IntConst(8), IntConst(1))
    @{start + 2:#x} StrmWrite(GetGlobalVar(4), {payload}, IntConst(1))
    @{start + 3:#x} StrmSend(GetGlobalVar(4))
"""
        output = compiler.transpile_asm(source + "    @0x20 Return(IntConst(0))")
        self.assertIn("sendByteMessage(8, 1)", output)
        self.assertIn("sendByteMessage(8, 2)", output)
        self.assertIn("engine.strm_write(engine.get_global(NETWORK_STREAM), engine.strm_read(stream, 1), 1)", output)
        self.assertIn("engine.strm_write(engine.get_global(NETWORK_STREAM), engine.rand(0, 1), 1)", output)

    def test_bounds_allow_direct_timer_math_but_keep_wrapping_and_signed_shifts(self):
        source = """
fn export#6 @ 0x0000:
    @0x0001 SetTimerDelay(GetLocalVar(0), Mul(Rand(IntConst(3), IntConst(15)), IntConst(1000)))
    @0x0002 Return(ShiftRight(GetLocalVar(0), IntConst(40)))
"""
        output = compiler.transpile_asm(source)
        self.assertIn("engine.set_timer_delay(index, engine.rand(3, 15) * 1000)", output)
        self.assertIn("return bit32.rshift(index, 8)", output)
        self.assertNotIn("function signed", output)
        discarded = source.replace("@0x0002", "@0x0002 Mul(Rand(IntConst(0), IntConst(3)), IntConst(2))\n    @0x0003")
        self.assertIn("local _ = engine.rand(0, 3) * 2", compiler.transpile_asm(discarded))
        overflow = source.replace("IntConst(15)", "IntConst(4000000)").replace("IntConst(40)", "IntConst(32)")
        output = compiler.transpile_asm(overflow)
        self.assertIn("multiply(engine.rand(3, 4000000), 1000)", output)
        self.assertIn("return signed(bit32.rshift(index, 0))", output)

    def test_random_bounds_only_simplify_when_the_sample_product_fits(self):
        source = """
fn export#6 @ 0x0000:
    @0x0001 Return(Mul(Rand(IntConst(0), IntConst(65537)), IntConst(5)))
"""
        output = compiler.transpile_asm(source)
        self.assertIn("return engine.rand(0, 65537) * 5", output)
        overflow = compiler.transpile_asm(source.replace("65537", "65538"))
        self.assertIn("return multiply(engine.rand(0, 65538), 5)", overflow)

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
        self.assertIn("ImageNotify = ignore", output)
        self.assertIn("Start = ignore", output)
        self.assertNotIn("Initialize = ignore", output)
        self.assertNotIn("Start = ignore", page)

    def test_animation_tracks_are_unsigned_resource_ids(self):
        body = struct.pack("<BBBBiBiBBII", 0, 17, 45, 0, 2, 0, 3, 1, 2, 65555, 0x80000001)
        raw = resource(body, 0)
        output = compiler.transpile_resource(raw)
        self.assertIn("return engine.create_anim(2, 3, 1, {65555, 2147483649})", output)
        listing = compiler.disassemble_resource(raw).replace("-2147483647", "0x80000001")
        self.assertEqual(compiler.transpile_asm(listing, "level_script"), output)

    def test_extra_level_exports_are_private_call_targets_with_shared_addresses(self):
        body = bytes([0, 17, 14, 9, 0, 0, 0, 1, 15, 0, 17, 65, 3, 0, 0, 1, 0, 0, 0])
        output = compiler.transpile_resource(resource(body, *([0] * 11), 9, 9, 0))
        self.assertNotIn("export_", output)
        self.assertEqual(output.count("local function playSound(sound)"), 1)
        self.assertLess(output.index("local function playSound"), output.index("function Describe"))
        self.assertIn("return engine.play_slot_sound(sound, 1)", output)
        self.assertIn("return playSound(argCount)", output)
        self.assertIn("function Start(...)", output)

    def test_private_export_dependencies_keep_public_aliases_and_argument_roles(self):
        output = compiler.transpile_asm("""
fn export#0 @ 0x0:
    @0x1 Return(Call(export#11, IntConst(2)))
fn export#1 @ 0x8:
    @0x9 Return(Call(export#13, IntConst(3)))
fn export#11 @ 0x10:
    @0x11 Return(Call(export#12, GetLocalVar(0)))
fn export#12 @ 0x20:
    @0x21 Return(PlaySlotSound(GetLocalVar(0), IntConst(1)))
fn export#13 @ 0x0:
    @0x1 Return(Call(export#11, IntConst(2)))
""")
        self.assertNotIn("export_", output)
        self.assertLess(output.index("local function playSound"), output.index("local function tryAction"))
        self.assertIn("local function tryAction(sound)\n    return playSound(sound)", output)
        self.assertIn("function Initialize()\n    return Describe(3)", output)

    def test_dynamic_release_reads_the_detached_slot(self):
        body = bytes([0, 17, 86, 62, 3, 0])
        dynamic = compiler.transpile_resource(resource(body + bytes([11, 1, 62, 3, 1]), 0))
        self.assertIn("return releaseDetached(engine.remove_view(engine.get_slot(language), 0), "
                      "engine.set_global(1, engine.get_slot(slot)))", dynamic)
        immediate = compiler.transpile_resource(resource(body + bytes([0, 1, 0, 0, 0]), 0))
        self.assertIn("return engine.remove_view(engine.get_slot(language), 1)", immediate)
        self.assertNotIn("releaseDetached", immediate)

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
        self.assertIn("assert(divisor ~= 0", output)
        self.assertIn("assert(dividend ~= -2147483648 or divisor ~= -1", output)
        self.assertIn("local0 = divide(-7, 2) return local0", output)
        self.assertIn("return clamp(10, -2, local0)", output)

    def test_utf16_literals_do_not_change_source_boundaries_or_calling_conventions(self):
        text = "Příběh 🌙\u0085BuildPage(\u2028ArgCount(\u2029GetArg("
        body = bytes([0, 17, 27]) + text.encode("utf-16-le") + bytes(2)
        listing = compiler.disassemble_resource(resource(body, 0))
        self.assertIn(text, listing)
        output = compiler.transpile_asm(listing)
        self.assertIn("function Describe(language)", output)
        self.assertIn(f'return "{text}"', output)
        output.encode("utf-8")
        for unit in (0xD800, 0xDFFF):
            with self.subTest(unit=unit), self.assertRaises(ValueError):
                compiler.transpile_resource(resource(struct.pack("<BBBHH", 0, 17, 27, unit, 0), 0))

    def test_wide_calls_and_locals_fit_the_luau_frame(self):
        count = 255
        header = struct.pack("<BBBiB", 0, 17, 14, 8 + count * 5, count)
        args = b"".join(struct.pack("<Bi", 0, n) for n in range(count))
        callee = bytes([0, 12, 254, 15, 17, 16, 0]) + struct.pack("<i", 254)
        output = compiler.transpile_resource(resource(header + args + callee, 0))
        self.assertIn("table.unpack({0, 1, 2", output)
        self.assertIn("writeArgument(args, 254, argCount)", output)
        self.assertIn("return readArgument(args, 254)", output)
        body = bytes([255, 12, 254, 3, 255, 17, 3, 254])
        output = compiler.transpile_resource(resource(body, 0))
        self.assertIn("local locals = table.create(255, 0)", output)
        self.assertIn("locals[255] = readArgument(args, 0)", output)
        self.assertIn("return locals[255]", output)

    def test_short_calls_check_argument_slots_at_the_point_of_use(self):
        body = bytes([
            0, 18, 3, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0,
            17, 14, 29, 0, 0, 0, 0,
            17, 14, 29, 0, 0, 0, 1, 3, 1,
            1, 12, 1, 0, 42, 0, 0, 0, 17, 3, 1,
        ])
        for exports in [(0,), (0, 29), (*([0] * 11), 29)]:
            with self.subTest(exports=exports):
                output = compiler.transpile_resource(resource(body, *exports))
                self.assertIn("writeArgument(args, 0, 42)", output)
                self.assertIn("return readArgument(args, 0)", output)
        output = compiler.transpile_asm("""
fn export#0 @ 0x0:
    @0x1 Return(Call(fn@0x10, GetLocalVar(0)))
fn @ 0x10:
    @0x11 Return(PlaySlotSound(GetLocalVar(0), IntConst(1)))
""")
        self.assertIn("local function playSound(sound)", output)
        self.assertNotIn("readArgument", output)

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

    def test_unsigned_word_spellings_match_binary_division_and_case_keys(self):
        body = struct.pack("<BBBBiBi", 0, 17, 7, 0, -9, 0, 2)
        raw = resource(body, 0)
        expected = compiler.transpile_resource(raw)
        self.assertIn("return divide(-9, 2)", expected)
        for word in ("0xfffffff7", "4294967287"):
            listing = compiler.disassemble_resource(raw).replace("IntConst(-9)", f"IntConst({word})")
            self.assertEqual(compiler.transpile_asm(listing, "level_script"), expected)
        output = compiler.transpile_asm("""
fn export#0 @ 0x0:
    @0x1 Switch(GetLocalVar(0); 0xffffffff=>0x3, -1=>0x4)
    @0x2 Return(Select(GetLocalVar(0); 0x80000000=>0x1, -2147483648=>0xfffffffd))
    @0x3 Return(IntConst(0xfffffffe))
    @0x4 Return(IntConst(99))
""")
        self.assertIn("if language == -1 then", output)
        self.assertIn("return -2", output)
        self.assertNotIn("return 99", output)
        self.assertIn("({[-2147483648] = -3})[language] or -1", output)
        for word in ("0x100000000", "-2147483649"):
            with self.assertRaises(ValueError):
                compiler.parse_command(f"IntConst({word})")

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

    def test_mutating_an_operand_preserves_reads_of_the_same_local(self):
        body = bytes([0, 17, 5, 3, 0, 4, 12, 0, 3, 1, 5, 3, 0, 12, 0, 0, 1, 0, 0, 0])
        output = compiler.transpile_resource(resource(body, 0))
        self.assertEqual(output.count("beforeUpdate(language)"), 2)
        independent = bytes([0, 17, 5, 3, 0, 12, 1, 3, 0])
        ordinary = bytes([0, 12, 0, 4, 3, 0, 3, 1, 17, 3, 0])
        for body in [independent, ordinary]:
            self.assertNotIn("beforeUpdate", compiler.transpile_resource(resource(body, 0)))

    def test_loops_with_multiple_entries_or_distinct_exits_keep_branch_order(self):
        body = bytes([
            1, 18, 3, 1, 0, 0, 0, 0, 0, 23, 0, 0, 0,
            12, 0, 4, 3, 0, 0, 1, 0, 0, 0,
            19, 3, 0, 3, 2, 13, 0, 0, 0, 17, 3, 0,
        ])
        output = compiler.transpile_resource(resource(body, 0))
        self.assertIn("step = if language == 0 then 3 else 2", output)
        self.assertIn("step = if local0 < arg1 then 2 else 4", output)
        output = compiler.transpile_asm("""
fn export#0 @ 0x0:
    @0x1 Switch(Rand(IntConst(0), IntConst(2)); 0=>0x3, 0=>0x5, 1=>0x5)
    @0x2 Goto(1)
    @0x3 SetGlobalVar(1, IntConst(1))
    @0x4 Goto(7)
    @0x5 SetGlobalVar(1, IntConst(2))
    @0x6 Goto(7)
    @0x7 Return(GetGlobalVar(1))
""")
        self.assertEqual(output.count("engine.rand("), 1)
        self.assertEqual(output.count("choice == 0"), 1)
        self.assertIn("if choice == 0 then\n                step = 3", output)
        self.assertIn("elseif choice == 1 then\n                step = 4", output)
        ordinary = compiler.transpile_asm("""
fn export#0 @ 0x0:
    @0x1 SetGlobalVar(0, Add(GetGlobalVar(0), IntConst(1)))
    @0x2 IfLess(GetGlobalVar(0), IntConst(3), 1)
    @0x3 Return(GetGlobalVar(0))
""")
        self.assertIn("while true do", ordinary)
        self.assertNotIn("local step", ordinary)

    def test_nested_closed_loops_finish_export_without_inventing_a_return(self):
        body = bytes([
            0, 18, 3, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0,
            18, 3, 0, 0, 0, 0, 0, 0, 13, 0, 0, 0,
            13, 1, 0, 0, 0,
        ])
        output = compiler.transpile_resource(resource(body, 0))
        callback = output.split("function Describe", 1)[1].split("local function ignore", 1)[0]
        self.assertEqual(callback.count("while true do"), 2)
        self.assertNotIn("return", callback)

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
        self.assertIn("teleportActor(actorSlot, engine.rand(-12, 24), 50)", fallback)
        self.assertIn("signed(choice + 1)", fallback)

        shared = source + """
fn export#6 @ 0x0050:
    @0x0051 Return(Call(fn@0x0020, GetLocalVar(0)))
"""
        self.assertIn("return dispatchEvent(index)", compiler.transpile_asm(shared))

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

    def test_scenery_helpers_keep_binding_depth_and_constructor_order(self):
        source = """
fn export#1 @ 0x0000:
    @0x01 InsertView(SetOrderAxis(BindToSlot(CreateAnim(3, 5, flags=1, tracks=[-1, 21]), 6), -10))
    @0x02 InsertView(SetOrderAxis(BindToSlot(CreateAnim(8, 5, flags=3, tracks=[22]), 7), -25))
    @0x03 InsertView(SetOrderAxis(BindToSlot(CreateAnim(9, 7, flags=0, tracks=[23]), 8), 0))
    @0x04 InsertView(SetOrderAxis(BindToSlot(CreateAnim(6, 8, flags=0, tracks=[24]), 9), Rand(0, 9)))
    @0x05 InsertView(BindToSlot(SetOrderAxis(CreateAnim(1, 2, flags=1, tracks=[25]), 3), 10))
    @0x06 Return(IntConst(0))
"""
        output = compiler.transpile_asm(source)
        self.assertIn("""local function placeDepthAnimation(x, y, flags, tracks, slot, depthOffset)
    local view = engine.create_anim(x, y, flags, tracks)
    engine.bind_to_slot(view, slot)
    engine.set_order_axis(view, depthOffset)
    engine.insert_view(view)
end""", output)
        self.assertIn("placeDepthAnimation(3, 5, 1, {4294967295, 21}, 6, -10)", output)
        self.assertIn("placeDepthAnimation(9, 7, 0, {23}, 8, 0)", output)
        self.assertIn("engine.bind_to_slot(engine.create_anim(6, 8, 0, {24}), 9), engine.rand(0, 9)", output)
        self.assertIn("engine.bind_to_slot(engine.set_order_axis(engine.create_anim(1, 2, 1, {25}), 3), 10)", output)

    def test_offset_obstacles_use_local_origins_without_hoisting_stream_reads(self):
        output = compiler.transpile_asm("""
fn @ 0x0000  ; place(x, y, stream)
    @0x01 InsertView(SetPosition(CreateObstacle(0, 0, 20, 10), GetLocalVar(0), GetLocalVar(1)))
    @0x02 InsertView(SetPosition(CreateObstacle(2, 0, 22, 10), GetLocalVar(0), GetLocalVar(1)))
    @0x03 InsertView(SetPosition(CreateObstacle(4, 0, 24, 10), GetLocalVar(0), GetLocalVar(1)))
    @0x04 InsertView(SetPosition(CreateObstacle(6, 0, 26, 10), StrmRead(GetLocalVar(2), 1), GetLocalVar(1)))
    @0x05 Return(IntConst(0))
""")
        self.assertIn("placeOffsetObstacle(0, 0, 20, 10, x, y)", output)
        self.assertIn("engine.set_position(engine.create_obstacle(6, 0, 26, 10), engine.strm_read(stream, 1), y)", output)
        self.assertEqual(output.count("engine.strm_read"), 1)

    def test_playback_runs_stop_at_branch_targets_and_different_repeat_modes(self):
        source = """
fn export#6 @ 0x0000:
    @0x01 IfNotEqual(IsServer(), 1, 0x04)
    @0x02 PlayAnim(GetSlot(6), 0)
    @0x03 PlayAnim(GetSlot(7), 0)
    @0x04 PlayAnim(GetSlot(8), 0)
    @0x05 PlayAnim(GetSlot(9), 0)
    @0x06 PlayAnim(GetSlot(10), 0)
    @0x07 PlayAnim(GetSlot(11), 1)
    @0x08 PlayAnim(GetSlot(12), Rand(0, 1))
    @0x09 Return(IntConst(0))
"""
        output = compiler.transpile_asm(source)
        self.assertIn("engine.play_anim(engine.get_slot(7), 0)\n    end", output)
        self.assertIn("for slot = 8, 10 do\n        engine.play_anim(engine.get_slot(slot), 0)", output)
        self.assertIn("engine.play_anim(engine.get_slot(11), 1)", output)
        self.assertIn("engine.play_anim(engine.get_slot(12), engine.rand(0, 1))", output)
        self.assertNotIn("for slot", compiler.transpile_asm(source.replace("GetSlot(9)", "GetSlot(8)")))

    def test_damage_steps_identify_the_frames_on_each_side_of_a_hit(self):
        source = """
fn export#4 @ 0x0000:
    ; varCount=2
    @0x0001 SetLocalVar(0, Div(GetGlobalVar(4), IntConst(2)))
    @0x0002 SetGlobalVar(4, Add(GetGlobalVar(4), IntConst(1)))
    @0x0003 SetLocalVar(1, Div(GetGlobalVar(4), IntConst(2)))
    @0x0004 IfEqual(GetLocalVar(0), GetLocalVar(1), 0x07)
    @0x0005 SeekAnim(GetSlot(IntConst(12)), GetLocalVar(0))
    @0x0006 PlayAnim(GetSlot(IntConst(12)), IntConst(0))
    @0x0007 Return(IntConst(0))
"""
        output = compiler.transpile_asm(source)
        self.assertIn("previousFrame = divide(engine.get_global(4), 2)", output)
        self.assertIn("currentFrame = divide(engine.get_global(4), 2)", output)
        self.assertIn("engine.seek_anim(engine.get_slot(12), previousFrame)", output)
        unrelated = source.replace("SetGlobalVar(4,", "SetGlobalVar(5,")
        self.assertNotIn("previousFrame", compiler.transpile_asm(unrelated))

    def test_timer_stream_and_mine_helpers_keep_their_own_roles(self):
        result = compiler.transpile_asm("""
fn @ 0x0010:
    ; varCount=1
    @0x0011 SetLocalVar(0, RegisterTimer(IntConst(-1), GetLocalVar(1), IntConst(2)))
    @0x0012 Return(SetTimerData(GetLocalVar(0), GetLocalVar(2)))
fn @ 0x0020:
    ; varCount=1
    @0x0021 SetLocalVar(0, StrmCreateMem(GetLocalVar(1), GetLocalVar(2)))
    @0x0022 Return(SetCommStrm(GetLocalVar(0)))
fn @ 0x0030:
    @0x0031 InsertView(CreateMine(GetLocalVar(0), GetLocalVar(1)))
    @0x0032 Return(IntConst(0))
""")
        self.assertIn("local function scheduleEvent(delayMs, timerData)", result)
        self.assertIn("local timer = engine.register_timer(-1, delayMs, 2)", result)
        self.assertIn("local function registerStream(capacity, growth)", result)
        self.assertIn("local stream = engine.strm_create_mem(capacity, growth)", result)
        self.assertIn("local function placeMines(x, y)", result)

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
