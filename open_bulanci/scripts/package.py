import argparse
import base64
import hashlib
import json
import plistlib
import shutil
import subprocess
import struct
import sys
import zipfile
import zlib
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools" / "bulanci_unpack"))
import bulanci_unpack as unpack

ICON = REPO / "open_bulanci" / "client" / "resources" / "bulanci.png"
PLAYER_FILE_ID = 65554
PALETTE_NAME = b"PLAYER.PAL"
PALETTE_BYTES = 256 * 4
EGA_PREFIX = struct.pack("<4I", 0, 0xAB, 0xAB00, 0xABAB)
WEB_FILES = (
    "index.html", "bulanci.png", "bg_start.jpg", "bulanci_client.js", "bulanci_client_bg.wasm",
    "wasi.js", "map_catalog.mjs", "map_worker.mjs", "replay_store.mjs",
    "manifest.webmanifest", "bulanci.svg", "offline.mjs",
)


def player_palette(image):
    start = image.find(EGA_PREFIX)
    if start < 0 or start + PALETTE_BYTES > len(image):
        raise ValueError("Missing or incomplete player palette")
    palette = image[start:start + PALETTE_BYTES]
    if any(palette[3::4]):
        raise ValueError("Expected 256 BGR0 player colors")
    return palette


def palette_file(original, palette):
    if len(original) < 4:
        raise ValueError("Missing embedded filename")
    name_len, = struct.unpack_from("<I", original)
    end = 4 + name_len
    if end + 12 > len(original) or original[4:end] != b"BULANCI.TMP":
        raise ValueError("Expected BULANCI.TMP in the player resource slot")
    filetime, length = struct.unpack_from("<QI", original, end)
    if not 0 < length <= len(original) - end - 12 or not original.startswith(b"MZ", -length):
        raise ValueError("Invalid BULANCI.TMP executable")
    return (struct.pack("<I", len(PALETTE_NAME)) + PALETTE_NAME
            + struct.pack("<QI", filetime, len(palette)) + palette)


def standalone_resources(payload, palette):
    headers, start, growth = unpack.parse_eap_bundle(payload)
    source = memoryview(payload)[start:]
    positions = {}
    data = bytearray()
    for entry in sorted(headers, key=lambda item: item.position):
        if entry.id in positions:
            raise ValueError(f"Duplicate resource ID {entry.id}")
        raw = unpack._slice_resource(entry, source)
        if entry.id == PLAYER_FILE_ID:
            if entry.class_id != unpack.CLASS_DSM_INNER:
                raise ValueError("Unexpected player resource class")
            raw = palette_file(raw, palette)
        elif entry.class_id == unpack.CLASS_DSM_INNER or raw.startswith(b"MZ"):
            raise ValueError(f"Unexpected embedded file in resource {entry.id}")
        positions[entry.id] = len(data), len(raw)
        data.extend(struct.pack("<I", entry.class_id))
        data.extend(raw)
    if PLAYER_FILE_ID not in positions:
        raise ValueError("Missing embedded player resource")
    table = bytearray(struct.pack("<ii", len(headers), growth))
    for entry in headers:
        table.extend(struct.pack("<IIIqI", unpack.CLASS_STREAM_RESOURCE_INFO, entry.id,
                                 entry.class_id, *positions[entry.id]))
    table.extend(data)
    return table


def compress_container(payload):
    stream = bytearray(struct.pack("<Iq", unpack.CONTAINER_MAGIC, 0))
    offsets = [len(stream)]
    for start in range(0, len(payload), unpack.CHUNK_SIZE):
        block = payload[start:start + unpack.CHUNK_SIZE]
        compressed = zlib.compress(block)
        stream.extend(compressed if len(compressed) < len(block) else block)
        offsets.append(len(stream))
    directory = zlib.compress(struct.pack(f"<{len(offsets)}q", *offsets))
    struct.pack_into("<q", stream, 4, len(stream))
    stream.extend(struct.pack("<qi", len(payload), len(directory)))
    stream.extend(directory)
    return stream


def build_data(image):
    overlay = unpack.find_pe_overlay_start(image)
    palette = player_palette(image[:overlay])
    payload, _ = unpack.decompress_container(image, overlay)
    return compress_container(standalone_resources(payload, palette))


def offline_worker(files):
    source = (REPO / "open_bulanci" / "web" / "offline-worker.js").read_bytes()
    checksums = {}
    for path in files:
        with path.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").digest()
        checksums[path.name] = "sha256-" + base64.b64encode(digest).decode("ascii")
    manifest = json.dumps(checksums, sort_keys=True).encode("ascii")
    version = hashlib.sha256(manifest + source).hexdigest()
    return f"const version = '{version}'\nconst files = ".encode("ascii") + manifest + b"\n" + source


def macos_info():
    import tomllib

    manifest = REPO / "open_bulanci" / "client" / "Cargo.toml"
    version = tomllib.loads(manifest.read_text(encoding="utf-8"))["package"]["version"]
    return plistlib.dumps({
        "CFBundleDisplayName": "Open Bulánci",
        "CFBundleName": "Open Bulánci",
        "CFBundleExecutable": "bulanci_client",
        "CFBundleIconFile": "bulanci.icns",
        "CFBundleIdentifier": "org.openbulanci.game",
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": version,
        "CFBundleVersion": version,
        "NSHighResolutionCapable": True,
        "NSLocalNetworkUsageDescription": "Find, join and host Bulánci matches on your local network.",
    })


def package_files(bin_dir, web_dir, macos=False):
    if web_dir:
        return [web_dir / name for name in WEB_FILES]
    if bin_dir:
        suffix = ".exe" if not macos and (bin_dir / "bulanci_client.exe").is_file() else ""
        client = bin_dir / ("bulanci_client" + suffix)
        optional = (bin_dir / (name + suffix) for name in ("bulanci_server", "arena_pack"))
        return [client, *(tool for tool in optional if tool.is_file())]
    return []


def main(argv=None):
    parser = argparse.ArgumentParser(description="Package Open Bulánci from a local game installation.")
    parser.add_argument("--data", type=Path, required=True, help="Original bulanci.exe")
    parser.add_argument("--out-dir", type=Path, required=True)
    builds = parser.add_mutually_exclusive_group()
    builds.add_argument("--bin-dir", type=Path, help="Directory containing the client, optional server and arena pack compiler")
    builds.add_argument("--macos-dir", type=Path, help="Build a macOS application from a native build directory")
    builds.add_argument("--web-dir", type=Path, help="Browser bundle produced by web/build_wasm.py")
    parser.add_argument("--zip", type=Path, help="Also write a ZIP containing the packaged files")
    args = parser.parse_args(argv)
    if args.web_dir and args.web_dir.resolve() == args.out_dir.resolve():
        parser.error("Choose an output directory separate from the browser build")
    app = args.out_dir / "Open Bulánci.app" if args.macos_dir else None
    sources = package_files(args.bin_dir or args.macos_dir, args.web_dir, macos=bool(app))
    for source in sources:
        if not source.is_file():
            parser.error(f"Missing build output {source}")
    contents = app / "Contents" if app else None
    archive = (contents / "Resources" if contents else args.out_dir) / "bulanci.dat"
    outputs = [args.out_dir / source.name for source in sources]
    if args.web_dir:
        outputs.append(args.out_dir / "offline-worker.js")
    if contents:
        outputs[0] = contents / "MacOS" / sources[0].name
        if args.zip and args.zip.resolve().is_relative_to(app.resolve()):
            parser.error("Choose a ZIP path outside the application")
    if args.zip and args.zip.resolve() in {path.resolve() for path in [args.data, archive, *sources, *outputs]}:
        parser.error("Choose a separate path for the ZIP")
    if args.data.resolve() == archive.resolve():
        parser.error("Choose an output directory separate from the input file")
    data = build_data(args.data.read_bytes())
    archive.parent.mkdir(parents=True, exist_ok=True)
    archive.write_bytes(data)
    for source, output in zip(sources, outputs):
        output.parent.mkdir(parents=True, exist_ok=True)
        if source.name == "index.html":
            page = source.read_bytes().replace(b'data-bundled="false"', b'data-bundled="true"')
            output.write_bytes(page)
        elif source.resolve() != output.resolve():
            shutil.copy2(source, output)
    if args.web_dir:
        *assets, worker = outputs
        worker.write_bytes(offline_worker([archive, *assets]))
    if contents:
        info = contents / "Info.plist"
        info.write_bytes(macos_info())
        icon = contents / "Resources" / "bulanci.icns"
        png = ICON.read_bytes()
        icon.write_bytes(struct.pack(">4sI4sI", b"icns", 16 + len(png), b"icp5", 8 + len(png)) + png)
        outputs.extend((info, icon))
        if sys.platform == "darwin":
            subprocess.run(["codesign", "--force", "--sign", "-", app], check=True)
            outputs.append(contents / "_CodeSignature" / "CodeResources")
    if args.zip:
        args.zip.parent.mkdir(parents=True, exist_ok=True)
        with zipfile.ZipFile(args.zip, "w") as bundle:
            bundle.write(archive, archive.relative_to(args.out_dir))
            for output in outputs:
                bundle.write(output, output.relative_to(args.out_dir), compress_type=zipfile.ZIP_DEFLATED)
    print(f"Wrote {archive} ({len(data):,} bytes)")


if __name__ == "__main__":
    main()
