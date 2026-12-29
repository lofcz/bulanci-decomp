import struct
import unittest

import bulanci_unpack as unpack


def sign(year, month, day, content, owner, edition, encoding="utf-16-le"):
    result = struct.pack("<I", year << 11 | month << 6 | day)
    for value in (content, owner):
        data = value.encode(encoding)
        width = 2 if encoding == "utf-16-le" else 1
        result += struct.pack("<i", len(data) // width) + data
    return result if edition is None else result + bytes([edition])


class SignTest(unittest.TestCase):
    def test_editor_record(self):
        data = sign(2006, 8, 26, "Noční směna", "SleepTeam Labs", 0)
        self.assertEqual(unpack.parse_sign(data), {
            "date": "2006-08-26", "content": "Noční směna", "copyright": "SleepTeam Labs",
            "encoding": "utf-16-le", "editionCode": 0,
        })

    def test_legacy_record(self):
        data = sign(2002, 3, 19, 'Level 1 "Dj Slaughter"', "SleepTeam Labs", 2, "cp1250")
        result = unpack.parse_sign(data)
        self.assertEqual(result["content"], 'Level 1 "Dj Slaughter"')
        self.assertEqual(result["copyright"], "SleepTeam Labs")
        self.assertEqual(result["editionCode"], 2)

    def test_early_records_can_include_an_edition(self):
        data = sign(2002, 3, 8, "Weapons", "SleepTeam Labs", 1, "cp1250")
        self.assertEqual(unpack.parse_sign(data)["editionCode"], 1)
        self.assertIsNone(unpack.parse_sign(data[:-1])["editionCode"])

    def test_malformed_record(self):
        data = sign(2002, 3, 13, "Exitus", "SleepTeam Labs", 1)
        for raw in (data[:-1], data + b"\0", data[:10], b"", data[:4] + b"\xff" * 4 + data[8:]):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                unpack.parse_sign(raw)


if __name__ == "__main__":
    unittest.main()
