"""Replay generated subband frames through VC8 and optionally the original PE."""

import argparse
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

VC = leaf.MAIN_REPO_ROOT / "tools/msvc8"
SYNTH = leaf.ROOT / "third_party" / library_build.MAD / "synth.c"
FILTER_BYTES = 2 * 2 * 2 * 16 * 8 * 4
STATE_BYTES = FILTER_BYTES + 12 + 2 * 1152 * 4
REFERENCE_SHA256 = "2f4e3f17d0aa7cabb4db7e4d0cb96f8a3209525ac80cc67738af3cf88be419de"


def cases():
    rng = random.Random(968)
    for layer, flags, slots in ((1, 0, 12), (2, 0, 36), (3, 0x1000, 18), (3, 0, 36)):
        for mode, channels in ((0, 1), (3, 2)):
            for options, rate, width in ((0, 44100, 32), (2, 22050, 16)):
                # VC8 mad_header, options, two channels of 36 x 32 subband
                # samples and a null overlap pointer. Synthesis ignores overlap.
                header = struct.pack("<II12xI4xI12xI", layer, mode, 44100, flags, options)
                values = (rng.randrange(-2**22, 2**22) for _ in range(2304))
                frame = header + struct.pack("<2304i4x", *values)
                yield frame, slots, rate, channels, width * slots


def run_vc8(work, frames):
    headers = library_build.prepare(library_build.MAD, work)
    (work / "synth.obj").write_bytes(leaf.compile_unit(SYNTH))
    (work / "frames.bin").write_bytes(b"".join(frames))
    env = os.environ.copy()
    for key in ("CL", "_CL_", "INCLUDE", "LINK", "_LINK_"):
        env.pop(key, None)
    env.setdefault("WINEDEBUG", "-all")
    env["LIB"] = ";".join(leaf.winpath(VC / sub) for sub in ("Lib", "PlatformSDK/Lib"))
    runner = [] if os.name == "nt" else ["wine"]
    cmd = [
        str(VC / "Bin/cl.exe"), "/nologo", "/W3", "/WX",
        *library_build.client_flags("CDSMpxDecoder"),
        "/I" + leaf.winpath(headers), "/I" + leaf.winpath(VC / "Include"),
        leaf.winpath(HERE / "fixture.c"), "synth.obj", "/Fefixture.exe",
    ]
    subprocess.run(runner + cmd, cwd=work, env=env, check=True)
    subprocess.run(runner + [str(work / "fixture.exe")], cwd=work, env=env, check=True)
    return (work / "states.bin").read_bytes()


def reference_states(frames):
    from unicorn import Uc, UC_ARCH_X86, UC_MODE_32
    from unicorn.x86_const import UC_X86_REG_EIP, UC_X86_REG_ESP

    image = leaf.reference_image()
    pe, = struct.unpack_from("<I", image, 60)
    base, = struct.unpack_from("<I", image, pe + 52)
    length, = struct.unpack_from("<I", image, pe + 80)
    count, optional = struct.unpack_from("<H12xH", image, pe + 6)
    cpu = Uc(UC_ARCH_X86, UC_MODE_32)
    cpu.mem_map(base, (length + 4095) & ~4095)
    for i in range(count):
        section = pe + 24 + optional + 40 * i
        rva, size, offset = struct.unpack_from("<III", image, section + 12)
        if size:
            cpu.mem_write(base + rva, image[offset:offset + size])

    # Map an isolated stack, zeroed mad_synth, input buffer and return address.
    cpu.mem_map(0x100000, 0x40000)
    sp, synth, frame, stop = 0x10FF00, 0x110000, 0x120000, 0x130000
    for data in frames:
        cpu.mem_write(sp, struct.pack("<III", stop, synth, frame))
        cpu.mem_write(frame, data)
        cpu.reg_write(UC_X86_REG_ESP, sp)
        cpu.emu_start(0x458E10, stop, count=5_000_000)
        if cpu.reg_read(UC_X86_REG_EIP) != stop:
            raise RuntimeError("Reference mad_synth_frame exceeded the instruction limit")
        yield bytes(cpu.mem_read(synth, STATE_BYTES))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", action="store_true", help="also replay the pinned PE in Unicorn")
    args = parser.parse_args()
    vectors = list(cases())
    frames = [row[0] for row in vectors]
    with tempfile.TemporaryDirectory() as tmp:
        actual = run_vc8(Path(tmp), frames)
    if len(actual) != len(frames) * STATE_BYTES:
        raise AssertionError(f"Unexpected synthesis output size {len(actual)}")
    reference = reference_states(frames) if args.reference else None
    phase = samples = 0
    for index, (_, slots, rate, channels, length) in enumerate(vectors):
        state = actual[index * STATE_BYTES:(index + 1) * STATE_BYTES]
        phase = (phase + slots) % 16
        metadata = struct.unpack_from("<IIHH", state, FILTER_BYTES)
        if metadata != (phase, rate, channels, length):
            raise AssertionError(f"Frame {index} has unexpected phase or PCM format {metadata}")
        if reference is not None:
            expected = next(reference)
            if expected != state:
                pos = next(i for i, pair in enumerate(zip(expected, state)) if pair[0] != pair[1])
                raise AssertionError(f"Frame {index} differs at mad_synth byte {pos}")
        samples += channels * length
    digest = hashlib.sha256(actual).hexdigest()
    if digest != REFERENCE_SHA256:
        raise AssertionError(f"Synthesis state changed, got SHA-256 {digest}")
    print(f"PASS {len(vectors)} frames, {samples} PCM samples, all synthesis state bytes")


if __name__ == "__main__":
    main()
