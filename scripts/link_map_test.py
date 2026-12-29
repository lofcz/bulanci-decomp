import struct
import unittest
from unittest.mock import Mock

from eh.funcinfo import PEReader
import link_map
import match_leaf


class LinkMapTest(unittest.TestCase):
    def setUp(self):
        self.pe = PEReader(match_leaf.reference_image())
        nt, = struct.unpack_from("<I", self.pe.data, 60)
        stamp, = struct.unpack_from("<I", self.pe.data, nt + 8)
        self.header = f" Timestamp is {stamp:x}\n Preferred load address is 00400000\n"

    def read(self, text):
        path = Mock()
        path.read_text.return_value = self.header + text
        return link_map.read_map(self.pe, path)

    def test_scoped_static_names(self):
        self.assertEqual(self.read(
            " 0001:00000000 _foo 00401000 f i main.obj\n"
            " 0001:00000010 _foo 00401010 f   archive:unit.obj\n"
            " 0000:00000000 _abs 00000000     <absolute>\n"),
            {"_foo": {("main.obj", 0x401000), ("unit.obj", 0x401010)}})

    def test_mismatched_map(self):
        for entry in ("0001:00000010 _foo 00401000 f a.obj",
                      "0001:00080000 _foo 00481000 f a.obj",
                      "0005:00000000 _foo 00401000 f a.obj"):
            with self.subTest(entry=entry), self.assertRaises(ValueError):
                self.read(entry)
        self.header = self.header.replace("00400000", "00500000")
        with self.assertRaises(ValueError):
            self.read("")
