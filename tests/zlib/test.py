"""Run with python -B tests/zlib/test.py using the repository VC8 toolchain."""

import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import zlib

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "scripts"))
import match_leaf as leaf

VENDOR = leaf.ROOT / "third_party" / "zlib-1.1.3"
VC = leaf.MAIN_REPO_ROOT / "tools" / "msvc8"
UNITS = ("adler32", "deflate", "infblock", "infcodes", "inffast",
         "inflate", "inftrees", "infutil", "trees", "zutil")

# SHA-256 of each complete zlib stream from the verified VC8 1.1.3 build.
# Cases are ordered by the DEFLATE block type field.
CASES = (
    ("stored", bytes([0, 255, 0, 128]),
     "57130bf9682382d1b16e83572b712fb1cf91fc57916ad375ca4fe578d5646e1f"),
    ("fixed", b"abc" * 4,
     "fabfe1e031f4a64e4d6305184f99ce64071d386cd6ff5ebbfdc7aa12490923cb"),
    ("dynamic", bytes(((i * i) >> 4) % 13 for i in range(2048)),
     "ca1b268aeaa4cca63afdbdd069691a4e31ffcb994ec2d5762aa96546550b5a5f"),
)


def build_and_run(work):
    objects = []
    for unit in UNITS:
        obj = work / (unit + ".obj")
        obj.write_bytes(leaf.compile_unit(VENDOR / (unit + ".c")))
        objects.append(obj.name)

    env = os.environ.copy()
    for key in ("CL", "_CL_", "INCLUDE", "LINK", "_LINK_"):
        env.pop(key, None)
    env.setdefault("WINEDEBUG", "-all")
    env["LIB"] = ";".join(leaf.winpath(VC / sub) for sub in ("Lib", "PlatformSDK/Lib"))
    runner = [] if os.name == "nt" else ["wine"]
    command = [
        str(VC / "Bin/cl.exe"), "/nologo", "/W3", "/WX",
        "/I" + leaf.winpath(VENDOR), "/I" + leaf.winpath(VC / "Include"),
        leaf.winpath(HERE / "fixture.c"), *objects, "/Fefixture.exe",
    ]
    subprocess.run(runner + command, cwd=work, env=env, check=True)
    subprocess.run(runner + [str(work / "fixture.exe")], cwd=work, env=env, check=True)


def main():
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        for name, raw, _ in CASES:
            (work / (name + ".raw")).write_bytes(raw)
        build_and_run(work)
        for block_type, (name, raw, digest) in enumerate(CASES):
            stream = (work / (name + ".z")).read_bytes()
            if (stream[2] >> 1) & 3 != block_type:
                raise AssertionError(f"{name} produced the wrong block type")
            if zlib.decompress(stream) != raw:
                raise AssertionError(f"{name} failed independent decompression")
            actual = hashlib.sha256(stream).hexdigest()
            if actual != digest:
                raise AssertionError(f"{name} stream changed, got SHA-256 {actual}")
            print(f"PASS {name} ({len(raw)} bytes to {len(stream)})")


if __name__ == "__main__":
    main()
