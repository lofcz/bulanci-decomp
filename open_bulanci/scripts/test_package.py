import base64
import hashlib
import json
import plistlib
import re
import struct
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

if __package__:
    from . import package
else:
    import package

unpack = package.unpack
RETAIL = package.REPO / "orig" / "bulanci.exe"
UPDATE = RETAIL.parent / "versions" / "bulanci_v1.82.exe"


def resources(payload):
    headers, start, growth = unpack.parse_eap_bundle(payload)
    data = memoryview(payload)[start:]
    return growth, {(h.id, h.class_id): unpack._slice_resource(h, data) for h in headers}


class PackageTests(unittest.TestCase):
    def test_retail_archives_preserve_all_resources_except_the_embedded_program(self):
        baseline = None
        for path in (RETAIL, UPDATE):
            with self.subTest(path=path):
                image = path.read_bytes()
                overlay = unpack.find_pe_overlay_start(image)
                original, _ = unpack.decompress_container(image, overlay)
                growth, expected = resources(original)
                program = expected[65554, 58]
                self.assertEqual(program[:15], struct.pack("<I", 11) + b"BULANCI.TMP")
                palette = package.player_palette(image[:overlay])
                self.assertEqual(len(palette), 1024)
                self.assertEqual(palette[-4:], b"\xff\xff\xff\0")
                expected[65554, 58] = (struct.pack("<I", 10) + b"PLAYER.PAL" + program[15:23]
                                       + struct.pack("<I", 1024) + palette)
                archive = package.build_data(image)
                payload, info = unpack.decompress_container(archive, 0)
                self.assertEqual(info.container_total_bytes, len(archive))
                self.assertFalse(b"BULANCI.TMP" in payload)
                self.assertFalse(b"This program cannot be run in DOS mode" in payload)
                actual_growth, actual = resources(payload)
                self.assertEqual(actual_growth, growth)
                self.assertEqual(list(actual), list(expected))
                for key, raw in expected.items():
                    self.assertTrue(actual[key] == raw, f"Changed resource {key}")
                if baseline is not None:
                    self.assertTrue(baseline == archive, "Retail builds produced different archives")
                baseline = archive

    def test_missing_palette_and_unexpected_embedded_files_are_rejected(self):
        with self.assertRaises(ValueError):
            package.player_palette(package.EGA_PREFIX)
        with self.assertRaises(ValueError):
            package.palette_file(struct.pack("<I", 4) + b"FILE", bytes(1024))

    def test_browser_package_includes_the_page_imports_and_map_worker(self):
        web = package.REPO / "open_bulanci" / "web"
        modules = set()
        pending = ["index.html"]
        while pending:
            current = pending.pop()
            if current in modules:
                continue
            modules.add(current)
            if current != "bulanci_client.js":
                source = (web / current).read_text(encoding="utf-8")
                pending.extend(re.findall(r"""['"]\./([^'"]+\.m?js)['"]""", source))
        self.assertEqual(modules - set(package.WEB_FILES), set())

    def test_macos_package_keeps_maps_and_the_server_outside_the_app(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            source = root / "build"
            source.mkdir()
            for name in ("bulanci_client", "bulanci_server"):
                path = source / name
                path.write_bytes(name.encode())
                path.chmod(0o755)
            output = root / "dist"
            archive = root / "game.zip"
            with mock.patch.object(package.sys, "platform", "linux"):
                package.main(["--data", str(RETAIL), "--out-dir", str(output),
                              "--macos-dir", str(source), "--zip", str(archive)])
            contents = "Open Bulánci.app/Contents"
            client = f"{contents}/MacOS/bulanci_client"
            assets = f"{contents}/Resources/bulanci.dat"
            metadata = f"{contents}/Info.plist"
            icon = f"{contents}/Resources/bulanci.icns"
            with zipfile.ZipFile(archive) as bundle:
                self.assertEqual(set(bundle.namelist()), {client, assets, metadata, icon, "bulanci_server"})
                info = plistlib.loads(bundle.read(metadata))
                self.assertEqual(info["CFBundleExecutable"], "bulanci_client")
                self.assertEqual(info["CFBundlePackageType"], "APPL")
                self.assertEqual(info["CFBundleIconFile"], "bulanci.icns")
                icons = bundle.read(icon)
                self.assertEqual(struct.unpack_from(">4sI4sI", icons), (b"icns", len(icons), b"icp5", len(icons) - 8))
                self.assertEqual(icons[16:], package.ICON.read_bytes())
                self.assertEqual(struct.unpack_from(">II", icons, 32), (32, 32))
                self.assertTrue(info["NSLocalNetworkUsageDescription"])
                self.assertEqual(bundle.read(client), b"bulanci_client")
                self.assertEqual(bundle.read("bulanci_server"), b"bulanci_server")
                self.assertTrue(bundle.read(assets) == package.build_data(RETAIL.read_bytes()))
                for name in (client, "bulanci_server"):
                    self.assertTrue(bundle.getinfo(name).external_attr >> 16 & 0o111)

    def test_native_and_browser_packages_include_only_runtime_files(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            source = root / "build"
            source.mkdir()
            (source / "debug.pdb").write_bytes(b"debug")
            for platform, mode, names in [
                ("unix", "bin", ("bulanci_client", "bulanci_server", "arena_pack")),
                ("windows", "bin", ("bulanci_client.exe", "bulanci_server.exe", "arena_pack.exe")),
                ("browser", "web", package.WEB_FILES),
            ]:
                with self.subTest(names=names):
                    expected = {name: name.encode() for name in names}
                    if mode == "web":
                        expected["index.html"] = b'<html data-bundled="false">'
                    for name, content in expected.items():
                        (source / name).write_bytes(content)
                    output = root / platform
                    archive = root / f"{platform}.zip"
                    package.main(["--data", str(RETAIL), "--out-dir", str(output),
                                  f"--{mode}-dir", str(source), "--zip", str(archive)])
                    if mode == "web":
                        self.assertEqual((source / "index.html").read_bytes(), expected["index.html"])
                        expected["index.html"] = b'<html data-bundled="true">'
                        worker = (output / "offline-worker.js").read_bytes()
                        catalog = json.loads(worker.splitlines()[1].removeprefix(b"const files = "))
                        self.assertEqual(set(catalog), {"bulanci.dat", *names})
                        for name, value in catalog.items():
                            digest = hashlib.sha256((output / name).read_bytes()).digest()
                            self.assertEqual(value, "sha256-" + base64.b64encode(digest).decode("ascii"))
                        expected["offline-worker.js"] = worker
                    with zipfile.ZipFile(archive) as bundle:
                        self.assertEqual(set(bundle.namelist()), {"bulanci.dat", *expected})
                        self.assertEqual({p.name for p in output.iterdir()}, {"bulanci.dat", *expected})
                        self.assertTrue(bundle.read("bulanci.dat") == (output / "bulanci.dat").read_bytes())
                        for name, content in expected.items():
                            self.assertEqual(bundle.read(name), content)
                            self.assertEqual((output / name).read_bytes(), content)


if __name__ == "__main__":
    unittest.main()
