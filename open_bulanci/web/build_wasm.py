#!/usr/bin/env python3
"""Build a browser bundle with Rust, vendored Luau and WASI SDK's C++ runtime."""

import argparse
import base64
import hashlib
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import tarfile
import tempfile
import urllib.request

WEB = Path(__file__).resolve().parent
PROJECT = WEB.parent
BUILD = PROJECT.parent / "build" / "rust"
TOOLS = BUILD / "wasm"
TARGET = "wasm32-unknown-unknown"
SDK_VERSION = "35.0"
BINDGEN_VERSION = "0.2.131"
SDK_SHA256 = {
    "arm64-linux": "9f80f1cf1a9fcbcd205a9ac1f0a73b3e979b1f21a91838969429a4fd6401c76d",
    "arm64-macos": "257b6c4cf1fa06006418c59e7c53a5ccf7d7020a8f18698ddef5550c17db3109",
    "arm64-windows": "954213d3a1dd008ae82d0b028a1721f51dc1dd4c41b1ec12595b8c7ebff4e7c5",
    "x86_64-linux": "92848e3c1e3ba924d88489232ab916af7e7ff143ae9dd5f0e437ee0ba4e88d72",
    "x86_64-macos": "6499bc021cfe4d9130505ea54e3fa2334c994db8839051fb400eefbbe55f3b52",
    "x86_64-windows": "1b7b1a913800d15a033e70ec0d2ea5809023e683e08d0d57fd88c752545935ab",
}
BINDGEN_SHA256 = {
    "aarch64-unknown-linux-musl": "7fee020e871fe4dc66dbda572e7a12f3d7d8178e026f7f287802d0c44daf5b42",
    "aarch64-apple-darwin": "b3aa94863df5fda275ba85dd57b3efbe594adf3112d2c21b869d6621da964c0a",
    "aarch64-pc-windows-msvc": "5242a3ad8f926a4bded3cdba1fffcc043cd24d1b1ffe1127e7c2fa5dea95abc8",
    "x86_64-unknown-linux-musl": "98086fb6ceb07d67906c476c7d1ea86fa1a0c6b8ccf5d1023acdaf7088fec862",
    "x86_64-apple-darwin": "562673e35c0bb5932bcf1ee24596156ad6a4e061f6e8661aea9ad93751626dcf",
    "x86_64-pc-windows-msvc": "35616827d8492f35aaca103a83ef0fe8a8f6b09b0f3996b892a79b80e5aebae2",
}


def install(repo, tag, name, digest, offline):
    directory = TOOLS / name
    if directory.is_dir():
        return directory
    archive = TOOLS / (name + ".tar.gz")
    with tempfile.TemporaryDirectory(dir=TOOLS) as temp:
        if not archive.is_file():
            if offline:
                raise RuntimeError(f"Missing tool archive {archive}")
            url = f"https://github.com/{repo}/releases/download/{tag}/{archive.name}"
            print(f"Downloading {name}", flush=True)
            partial = Path(temp) / archive.name
            with urllib.request.urlopen(url, timeout=90) as response, partial.open("wb") as file:
                shutil.copyfileobj(response, file)
            archive = partial
        with archive.open("rb") as file:
            if hashlib.file_digest(file, "sha256").hexdigest() != digest:
                raise RuntimeError(f"Checksum mismatch for {archive.name}")
        with tarfile.open(archive, "r:gz") as package:
            package.extractall(temp, filter="data")
        (Path(temp) / name).rename(directory)
    return directory


def tools(offline):
    system = platform.system()
    cpu = platform.machine().lower()
    arch = {"amd64": "x86_64", "aarch64": "arm64"}.get(cpu, cpu)
    sdk_host = arch + "-" + {"Darwin": "macos"}.get(system, system.lower())
    if sdk_host not in SDK_SHA256:
        raise RuntimeError(f"No bundled toolchain for {sdk_host}")
    triple = {"Darwin": "apple-darwin", "Linux": "unknown-linux-musl", "Windows": "pc-windows-msvc"}
    cli_host = arch.replace("arm64", "aarch64") + "-" + triple[system]
    sdk = install("WebAssembly/wasi-sdk", f"wasi-sdk-{SDK_VERSION.split('.')[0]}",
                  f"wasi-sdk-{SDK_VERSION}-{sdk_host}", SDK_SHA256[sdk_host], offline)
    cli = install("wasm-bindgen/wasm-bindgen", BINDGEN_VERSION,
                  f"wasm-bindgen-{BINDGEN_VERSION}-{cli_host}", BINDGEN_SHA256[cli_host], offline)
    return sdk, cli / ("wasm-bindgen.exe" if os.name == "nt" else "wasm-bindgen")


def cargo_env(sdk):
    env = os.environ.copy()
    suffix = ".exe" if os.name == "nt" else ""
    for variable, tool in (("CC", "clang"), ("CXX", "clang++"), ("AR", "llvm-ar")):
        env[f"{variable}_wasm32_unknown_unknown"] = str(sdk / "bin" / (tool + suffix))
    libs = sdk / "share/wasi-sysroot/lib/wasm32-wasip1"
    flags = [
        f"-Lnative={libs / 'eh'}", f"-Lnative={libs}",
        "-Clink-arg=-lc++abi", "-Clink-arg=-lunwind",
        "-Clink-arg=-lwasi-emulated-process-clocks", "-Clink-arg=-lc",
        "-Clink-arg=--export=__wasm_call_ctors",
    ]
    env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    env.setdefault("CARGO_HOME", str(BUILD / "cargo"))
    env["CARGO_TARGET_DIR"] = str(BUILD / "wasm-target")
    (BUILD / "tmp").mkdir(exist_ok=True)
    env["TMPDIR"] = env["TEMP"] = env["TMP"] = str(BUILD / "tmp")
    return env


def link_wasi(js):
    source = js.read_text(encoding="utf-8")
    source, imports = re.subn(r'^import \* as \w+ from "wasi_snapshot_preview1";?\n', "",
                              source, flags=re.MULTILINE)
    source, bindings = re.subn(r'(?:^[ \t]*"wasi_snapshot_preview1": \w+,\n)+',
                               '        "wasi_snapshot_preview1": createWasi(() => wasm.memory),\n',
                               source, flags=re.MULTILINE)
    if imports == 0 or bindings != 1 or source.count("wasm.__wbindgen_start();") != 1:
        raise RuntimeError("Unexpected wasm-bindgen WASI imports")
    source = source.replace("wasm.__wbindgen_start();", "wasm.__wasm_call_ctors();\n    wasm.__wbindgen_start();")
    js.write_text('import { createWasi } from "./wasi.js";\n' + source, encoding="utf-8")
    shutil.copyfile(WEB / "wasi.js", js.with_name("wasi.js"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, default=TOOLS / "site")
    parser.add_argument("--debug", action="store_true", help="Build a development client")
    parser.add_argument("--core", action="store_true", help="Build just the core crate")
    parser.add_argument("--offline", action="store_true", help="Use only locally cached tools and crates")
    args = parser.parse_args()
    TOOLS.mkdir(parents=True, exist_ok=True)
    sdk, bindgen = tools(args.offline)
    env = cargo_env(sdk)
    package = "bulanci_core" if args.core else "bulanci_client"
    cargo = ["cargo", "build", "--locked", "-p", package, "--target", TARGET]
    if not args.debug:
        cargo.append("--release")
    if args.offline:
        cargo.append("--offline")
    subprocess.run(cargo, env=env, cwd=PROJECT, check=True)
    if args.core:
        return
    profile = "debug" if args.debug else "release"
    wasm = Path(env["CARGO_TARGET_DIR"]) / TARGET / profile / f"{package}.wasm"
    output = args.out_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    subprocess.run([bindgen, "--target", "web", "--no-typescript", "--out-dir", output, wasm],
                   env=env, check=True)
    link_wasi(output / f"{package}.js")
    for name in ("index.html", "map_catalog.mjs", "map_worker.mjs", "replay_store.mjs",
                 "offline.mjs", "manifest.webmanifest"):
        shutil.copyfile(WEB / name, output / name)
    shutil.copyfile(PROJECT / "assets/images/bg_start.jpg", output / "bg_start.jpg")
    icon = PROJECT / "client/resources/bulanci.png"
    shutil.copyfile(icon, output / icon.name)
    pixels = base64.b64encode(icon.read_bytes()).decode("ascii")
    (output / "bulanci.svg").write_text(
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">'
        f'<image width="32" height="32" style="image-rendering:pixelated" href="data:image/png;base64,{pixels}"/>'
        '</svg>', encoding="utf-8")
    print(f"Browser build ready in {output}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, tarfile.TarError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from error
