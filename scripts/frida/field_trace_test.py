from collections import Counter
import struct
import unittest

import field_trace as trace
import field_watch as perf
import gzip_stream


class Samples(unittest.TestCase):
    def ring(self, head, tail):
        ring = bytearray(4096 + 64)
        struct.pack_into("=4Q", ring, perf.METADATA_HEAD, head, tail, 4096, 64)
        return ring

    def test_instruction_pointer_wraps_at_page_boundary(self):
        ring = self.ring(88, 56)
        perf.HEADER.pack_into(ring, 4096 + 56, perf.PERF_RECORD_SAMPLE, 0, 16)
        perf.U64.pack_into(ring, 4096, 0x42BEC7)
        struct.pack_into("=IHHQ", ring, 4104, perf.PERF_RECORD_SAMPLE, 0, 16, 0x42BEC7)
        hits = Counter()
        perf.drain(ring, hits)
        perf.drain(ring, hits)
        self.assertEqual(hits, {"0x42bec7": 2})

    def test_lost_and_truncated_samples_are_errors(self):
        for kind, length, head in [(perf.PERF_RECORD_LOST, 24, 24),
                                   (perf.PERF_RECORD_SAMPLE, 16, 8),
                                   (perf.PERF_RECORD_SAMPLE, 8, 8),
                                   (perf.PERF_RECORD_SAMPLE, 16, 80)]:
            with self.subTest(kind=kind, length=length, head=head):
                ring = self.ring(head, 0)
                perf.HEADER.pack_into(ring, 4096, kind, 0, length)
                with self.assertRaises(RuntimeError):
                    perf.drain(ring, Counter())

    def test_missing_lifetime_or_constructor_only_control_is_inconclusive(self):
        with self.assertRaisesRegex(ValueError, "lifetimes"):
            trace.validate("app", [], [], 2, True)
        for hits in ({}, {"0x42b314": 1}):
            record = dict(name="CDSApp", begin=0, end=2, fields={"mouseIndex": dict(nextPC=hits)})
            with self.assertRaisesRegex(ValueError, "independent accesses"):
                trace.validate("app", [record], [], 2, True)

    def test_exit_sound_can_only_start_after_the_final_menu_frame(self):
        watches = [dict(name=name, begin=0, end=3, fields={
            field: dict(nextPC={"init": 1, "command": 1}) for field in fields
        }) for name, fields in trace.CASES["menu"].items()]

        def replay(exits):
            events = []
            for frame, digest in enumerate(("first", "last"), 1):
                events.append(dict(frame=frame, sha256=digest))
                events.extend(dict(event="menuExit", frame=f) for f in exits if f == frame)
            events.append(dict(event="finished", result=0, released=True))
            events.append(dict(event="fields", descriptors=[11], casts={"13": 1}))
            return trace.validate("menu", watches, events, 2, False)

        for exits in ([], [1], [1, 2], [2, 2]):
            with self.subTest(exits=exits), self.assertRaisesRegex(ValueError, "close the menu"):
                replay(exits)
        self.assertEqual(replay([2])["exitFrame"], 2)


class Config(unittest.TestCase):
    def test_wide_names_are_counted_in_code_units(self):
        for profiles in (1, 4, 7):
            header = bytes((180, profiles)) + bytes(profiles * 6)
            bindings = bytearray()
            for index in range(6):
                name = ("Ž🛏" * index).encode("utf-16le")
                bindings.extend(struct.pack("<BBI", index, 0, len(name) // 2) + name)
            settings = bytes(22) + struct.pack("<iiI", -8, 3, 4) + b"test" + bytes(4)
            raw = header + bindings + settings
            blob = gzip_stream.encode(raw)
            saved, offset = trace.profile(blob)
            self.assertEqual(saved, raw)
            self.assertEqual(offset, len(header) + len(bindings) + 22)
            wide, wide_offset = trace.profile(blob, trace.MARKER, clear_names=False)
            self.assertEqual(wide_offset, offset)
            self.assertEqual(wide[:offset], raw[:offset])
            self.assertEqual(wide[offset:offset + 4], struct.pack("<i", trace.MARKER))
            self.assertEqual(wide[offset + 4:], raw[offset + 4:])
            control, pos = trace.profile(blob, 0)
            variant, other = trace.profile(blob, trace.MARKER)
            self.assertEqual(pos, len(header) + 6 * 6 + 22)
            self.assertEqual(pos, other)
            self.assertEqual(variant[pos + 4:], settings[26:])
            self.assertEqual([i for i, (x, y) in enumerate(zip(control, variant)) if x != y],
                             list(range(pos, pos + 4)))
            self.assertEqual(trace.profile(gzip_stream.encode(variant)), (variant, pos))

    def test_truncated_record_is_rejected(self):
        raw = bytes([180, 1]) + bytes(6 + 6 * 6 + 22 + 16)
        for end in range(len(raw)):
            with self.subTest(end=end):
                with self.assertRaises(ValueError):
                    trace.profile(gzip_stream.encode(raw[:end]))


if __name__ == "__main__":
    unittest.main()
