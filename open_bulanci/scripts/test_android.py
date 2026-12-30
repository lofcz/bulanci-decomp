import json
import os
import struct
import tempfile
import unittest
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

if __package__:
    from . import package_android as android
else:
    import package_android as android


class AndroidPackageTests(unittest.TestCase):
    def test_manifest_and_toolchain_agree(self):
        manifest = ET.parse(android.ANDROID / "AndroidManifest.xml")
        attributes = manifest.find("uses-sdk").attrib
        ns = "{http://schemas.android.com/apk/res/android}"
        self.assertEqual(int(attributes[ns + "minSdkVersion"]), android.MIN_SDK)
        self.assertEqual(int(attributes[ns + "targetSdkVersion"]), android.SDK)
        self.assertEqual(manifest.find("application").get(ns + "icon"), "@drawable/bulanci")
        activity = manifest.find("application/activity")
        self.assertEqual(activity.find("meta-data").get(ns + "value"), "bulanci_client")
        self.assertEqual(activity.get(ns + "screenOrientation"), "sensorLandscape")

    def test_packaged_arguments_are_optional_and_keep_unicode(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            dex = root / "classes.dex"
            dex.write_bytes(b"dex")
            for launch in [[], ["--mute", "--name", "Žofka"]]:
                apk = root / f"game-{len(launch)}.apk"
                android.write_package(apk, b"game", launch, dex, [])
                with zipfile.ZipFile(apk) as archive:
                    self.assertEqual(archive.read("assets/bulanci.dat"), b"game")
                    self.assertEqual(archive.read("classes.dex"), b"dex")
                    if launch:
                        self.assertEqual(json.loads(archive.read("assets/launch.json")), launch)
                    else:
                        self.assertNotIn("assets/launch.json", archive.namelist())

    @unittest.skipUnless(os.environ.get("OPEN_BULANCI_APK"), "requires a universal APK")
    def test_universal_apk_contains_the_game_and_loadable_binaries_for_each_cpu(self):
        exe = (android.package.REPO / "orig" / "bulanci.exe").read_bytes()
        path = Path(os.environ["OPEN_BULANCI_APK"])
        with zipfile.ZipFile(path) as apk, path.open("rb") as raw:
            self.assertIsNone(apk.testzip())
            self.assertEqual(apk.read("res/drawable-mdpi-v4/bulanci.png"), android.package.ICON.read_bytes())
            self.assertEqual(apk.read("assets/bulanci.dat"), android.package.build_data(exe))
            self.assertTrue(apk.read("classes.dex").startswith(b"dex\n"))
            self.assertFalse(any(name.endswith((".exe", ".keystore")) for name in apk.namelist()))
            for abi, machine in [("arm64-v8a", 183), ("x86_64", 62)]:
                for library in ["libbulanci_client.so", "libc++_shared.so"]:
                    with self.subTest(abi=abi, library=library):
                        item = apk.getinfo(f"lib/{abi}/{library}")
                        self.assertEqual(item.compress_type, zipfile.ZIP_STORED)
                        raw.seek(item.header_offset + 26)
                        name, extra = struct.unpack("<HH", raw.read(4))
                        raw.seek(name + extra, os.SEEK_CUR)
                        self.assertEqual(raw.tell() % 16384, 0)
                        elf = apk.read(item)
                        self.assertEqual(elf[:6], b"\x7fELF\x02\x01")
                        self.assertEqual(struct.unpack_from("<H", elf, 18)[0], machine)
                        program_offset, = struct.unpack_from("<Q", elf, 32)
                        size, count = struct.unpack_from("<HH", elf, 54)
                        loads = []
                        for i in range(count):
                            segment = program_offset + i * size
                            if struct.unpack_from("<I", elf, segment)[0] == 1:
                                loads.append(struct.unpack_from("<Q", elf, segment + 48)[0])
                        self.assertTrue(loads and min(loads) >= 16384)
                        if library == "libbulanci_client.so":
                            self.assertIn(b"ANativeActivity_onCreate\0", elf)
                            self.assertIn(b"android_main\0", elf)


if __name__ == "__main__":
    unittest.main()
