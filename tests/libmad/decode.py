"""Verify VC8 decoding against a generated-signal digest from MPX ReadPCM."""

import hashlib
import os
from pathlib import Path
import random
import struct
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "scripts"))
import library_build
import match_leaf as leaf

EXPECTED = "e01cdfcdcb9dc93782d1aae2fa1eb75713c1a0a80c151fd3eb4587e2bd685831"
FRAMES = 160


def noise_frame(index):
    # MPEG-1 Layer II at 128 kb/s. Carry fractional bytes across frames.
    size, fraction = divmod(144 * 128000, 44100)
    padding = (index * fraction % 44100 + fraction) // 44100
    header = bytes((0xff, 0xfd, 0x80 | padding << 1, 0))
    bits = []
    active = []
    for band, width in enumerate([4] * 11 + [3] * 12 + [2] * 4):
        for channel in range(2):
            allocated = band in (0, 3, 11, 23)
            bits.append(format(int(allocated), f"0{width}b"))
            if allocated:
                active.append(channel)
    # One scale factor per active channel/subband and grouped ternary samples.
    bits.extend("10" for _ in active)
    bits.extend(format(14 + channel, "06b") for channel in active)
    rng = random.Random(index)
    bits.extend(format(rng.randrange(27), "05b") for _ in range(12 * len(active)))
    length = size + padding - len(header)
    return header + int("".join(bits).ljust(8 * length, "0"), 2).to_bytes(length, "big")


def decode(work):
    vc = leaf.MAIN_REPO_ROOT / "tools/msvc8"
    stage = library_build.prepare(library_build.MAD, work)
    env = os.environ.copy()
    for key in ("CL", "_CL_", "INCLUDE", "LINK", "_LINK_"):
        env.pop(key, None)
    env.setdefault("WINEDEBUG", "-all")
    env["LIB"] = ";".join(leaf.winpath(vc / sub) for sub in ("Lib", "PlatformSDK/Lib"))
    runner = [] if os.name == "nt" else ["wine"]
    sources = [stage / (name + ".c") for name in
               "bit frame huffman layer12 layer3 stream synth timer".split()]
    flags = library_build.flags(library_build.MAD, "frame.c")
    if any(library_build.flags(library_build.MAD, f.name) != flags for f in sources):
        raise ValueError("libmad units require separate compiler settings")
    cmd = [
        str(vc / "Bin/cl.exe"), "/nologo", *flags, "/WX",
        "/I" + leaf.winpath(stage / "msvc++"), "/I" + leaf.winpath(stage),
        "/I" + leaf.winpath(vc / "Include"),
        *map(leaf.winpath, sources), leaf.winpath(HERE / "decode.c"), "/Fedecode.exe",
    ]
    subprocess.run(runner + cmd, cwd=work, env=env, check=True)
    (work / "noise.bin").write_bytes(b"".join(map(noise_frame, range(FRAMES))))
    subprocess.run(runner + [str(work / "decode.exe")], cwd=work, env=env, check=True)
    return (work / "samples.bin").read_bytes()


def main():
    with tempfile.TemporaryDirectory() as tmp:
        samples = decode(Path(tmp))
    if len(samples) != FRAMES * 2304 * 4:
        raise AssertionError(f"Unexpected Q28 output size {len(samples)}")
    # The reference MPX stream is interleaved, rounded and saturated to s16.
    digest = hashlib.sha256()
    for frame in struct.iter_unpack("<2304i", samples):
        stereo = (x for pair in zip(frame[:1152], frame[1152:]) for x in pair)
        pcm = (max(-32768, min(32767, (x + 4096) >> 13)) for x in stereo)
        digest.update(struct.pack("<2304h", *pcm))
    if digest.hexdigest() != EXPECTED:
        raise AssertionError(f"Unexpected interleaved output {digest.hexdigest()}")
    print(f"PASS {FRAMES} stereo frames, {len(samples) // 4} samples")


if __name__ == "__main__":
    main()
