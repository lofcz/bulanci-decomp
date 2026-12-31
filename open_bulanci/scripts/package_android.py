import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
import zipfile
from pathlib import Path

if __package__:
    from . import package
else:
    import package

ROOT = package.REPO / "open_bulanci"
ANDROID = ROOT / "android"
NDK = "28.2.13676358"
BUILD_TOOLS = "35.0.0"
SDK = 35
MIN_SDK = 26
TARGETS = {"arm64-v8a": "aarch64-linux-android", "x86_64": "x86_64-linux-android"}


def executable(directory, name):
    suffix = ""
    if sys.platform == "win32":
        suffix = ".bat" if name in ("d8", "apksigner") else ".exe"
    path = directory / (name + suffix)
    if not path.is_file():
        raise FileNotFoundError(f"Missing Android tool {path}")
    return path


def toolchain(ndk):
    host = {"darwin": "darwin", "win32": "windows", "linux": "linux"}[sys.platform]
    return ndk / "toolchains" / "llvm" / "prebuilt" / (host + "-x86_64")


def rust_environment(llvm, target):
    binary = llvm / "bin"
    clang = str(binary / f"{target}{MIN_SDK}-clang")
    suffix = ".cmd" if sys.platform == "win32" else ""
    key = target.replace("-", "_")
    return {
        f"CC_{key}": clang + suffix,
        f"CXX_{key}": clang + "++" + suffix,
        f"AR_{key}": str(executable(binary, "llvm-ar")),
        f"CARGO_TARGET_{key.upper()}_LINKER": clang + suffix,
    }


def build_native(llvm, target_dir, abi, work):
    target = TARGETS[abi]
    env = {**os.environ, **rust_environment(llvm, target)}
    subprocess.run([
        "cargo", "rustc", "--release", "--locked", "--target", target,
        "-p", "bulanci_client", "--lib", "--crate-type", "cdylib",
    ], cwd=ROOT, env=env, check=True)
    lib = work / "lib" / abi
    lib.mkdir(parents=True)
    strip = executable(llvm / "bin", "llvm-strip")
    sources = (
        target_dir / target / "release" / "libbulanci_client.so",
        llvm / "sysroot" / "usr" / "lib" / target / "libc++_shared.so",
    )
    for source in sources:
        subprocess.run([strip, "--strip-unneeded", "-o", lib / source.name, source], check=True)
    return [lib / source.name for source in sources]


def build_activity(tools, api, work):
    classes = work / "java"
    classes.mkdir()
    subprocess.run([
        "javac", "-encoding", "UTF-8", "--release", "8", "-classpath", api,
        "-d", classes, ANDROID / "BulanciActivity.java",
    ], check=True)
    subprocess.run([
        executable(tools, "d8"), "--min-api", str(MIN_SDK), "--lib", api,
        "--output", work, *sorted(classes.rglob("*.class")),
    ], check=True)
    return work / "classes.dex"


def write_package(apk, data, launch, dex, libs, pack=None):
    with zipfile.ZipFile(apk, "a") as out:
        out.write(dex, "classes.dex")
        out.writestr("assets/bulanci.dat", data)
        if pack:
            out.write(pack, "assets/arenas.pack")
        if launch:
            out.writestr("assets/launch.json", json.dumps(launch))
        for lib in libs:
            out.write(lib, f"lib/{lib.parent.name}/{lib.name}")


def sign_debug(tools, apk, output):
    home = Path(os.environ.get("ANDROID_USER_HOME", Path.home() / ".android"))
    key = home / "debug.keystore"
    if not key.exists():
        home.mkdir(parents=True, exist_ok=True)
        subprocess.run([
            "keytool", "-genkeypair", "-keystore", key, "-storepass", "android",
            "-keypass", "android", "-alias", "androiddebugkey", "-keyalg", "RSA",
            "-keysize", "2048", "-validity", "10000", "-dname", "CN=Android Debug,O=Android,C=US",
        ], check=True)
    signer = executable(tools, "apksigner")
    subprocess.run([
        signer, "sign", "--ks", key, "--ks-pass", "pass:android",
        "--ks-key-alias", "androiddebugkey", "--out", output, apk,
    ], check=True)
    subprocess.run([signer, "verify", output], check=True)


def build(args, work):
    tools = args.sdk / "build-tools" / BUILD_TOOLS
    api = args.sdk / "platforms" / f"android-{SDK}" / "android.jar"
    llvm = toolchain(args.ndk or args.sdk / "ndk" / NDK)
    version = tomllib.loads((ROOT / "client" / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    apk = work / "package.apk"
    aapt = executable(tools, "aapt2")
    resources = work / "res"
    drawable = resources / "drawable-mdpi"
    drawable.mkdir(parents=True)
    shutil.copyfile(package.ICON, drawable / package.ICON.name)
    compiled = work / "resources.zip"
    subprocess.run([aapt, "compile", "--no-crunch", "--dir", resources, "-o", compiled], check=True)
    subprocess.run([
        aapt, "link", "-I", api, "--manifest", ANDROID / "AndroidManifest.xml",
        "--version-name", version, "-o", apk, compiled,
    ], check=True)
    data = package.build_data(args.data.read_bytes())
    dex = build_activity(tools, api, work)
    metadata = subprocess.check_output([
        "cargo", "metadata", "--locked", "--no-deps", "--format-version", "1",
    ], cwd=ROOT)
    target_dir = Path(json.loads(metadata)["target_directory"])
    libs = []
    for abi in dict.fromkeys(args.abi or TARGETS):
        libs.extend(build_native(llvm, target_dir, abi, work))
    write_package(apk, data, args.launch, dex, libs, args.pack)
    align = executable(tools, "zipalign")
    aligned = work / "aligned.apk"
    subprocess.run([align, "-P", "16", "4", apk, aligned], check=True)
    ready = aligned
    if not args.unsigned:
        ready = work / "signed.apk"
        sign_debug(tools, aligned, ready)
    subprocess.run([align, "-c", "-P", "16", "4", ready], check=True)
    ready.replace(args.out)


def main(argv=None):
    parser = argparse.ArgumentParser(description="Build Open Bulánci for Android with a local debug signature")
    parser.add_argument("--data", required=True, type=Path, help="Original bulanci.exe")
    parser.add_argument("--pack", type=Path, help="Include a custom arena pack for all local and network matches")
    parser.add_argument("--out", required=True, type=Path, help="Destination APK")
    parser.add_argument("--sdk", type=Path, default=os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT"))
    parser.add_argument("--ndk", type=Path, default=os.environ.get("ANDROID_NDK_HOME"))
    parser.add_argument("--abi", choices=TARGETS, action="append", help="Repeat to select ABIs, defaults to both")
    parser.add_argument("--unsigned", action="store_true", help="Leave the package unsigned for separate signing")
    parser.add_argument("--launch", nargs=argparse.REMAINDER, help="Bake extra game arguments into this build")
    args = parser.parse_args(argv)
    if args.pack:
        if not args.pack.is_file() or args.pack.suffix != ".pack":
            parser.error("Choose an existing .pack file")
        if "--pack" in (args.launch or ()):
            parser.error("Choose a bundled pack or a launch path for --pack")
        with args.pack.open("rb") as pack:
            if pack.read(8) != b"BLKP\x02\0\0\0":
                parser.error("Use arena_pack to compile the arena sources")
    if not args.sdk:
        parser.error("Set ANDROID_HOME or pass --sdk")
    if args.out.suffix.lower() != ".apk" or args.out.resolve() == args.data.resolve():
        parser.error("Choose a separate .apk file")
    args.sdk = args.sdk.resolve()
    if args.ndk:
        args.ndk = args.ndk.resolve()
    args.out.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=args.out.parent) as tmp:
        build(args, Path(tmp).resolve())
    print(args.out)


if __name__ == "__main__":
    main()
