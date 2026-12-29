"""Reproduce the VC8 library builds from checksummed upstream source."""

import hashlib
import os
from pathlib import Path
import subprocess


ROOT = Path(__file__).resolve().parents[1]
VENDOR = ROOT / "third_party"
SUMS = VENDOR / "SHA256SUMS"
JPEG = "jpeg-6b"
ZLIB = "zlib-1.1.3"
MAD = "libmad-0.15.1b"
# The Q28 multiply at 457b7f uses libmad's MSVC Intel backend. This also
# keeps the synthesis window at full precision without a preshift.
MAD_FPM = "/DFPM_INTEL"
CLIENTS = {
    "CBulanci": (JPEG,),
    "CDSGZipStream": (ZLIB,),
    "CDSJpegImage": (JPEG,),
    "CDSDsmFile": (JPEG,),
    "CDSMpx": (MAD,),
    "CDSMpxDecoder": (MAD,),
}


def checksums():
    return {path: digest for digest, path in
            (line.split("  ", 1) for line in SUMS.read_text().splitlines())}


def sources():
    return {"third_party/" + name for name in checksums() if name.endswith(".c")}


def inputs(source):
    """Track upstream files and adaptations instead of temporary build paths."""
    path = Path(source)
    packages = (path.parent.name,) if path.suffix == ".c" else CLIENTS.get(path.stem, ())
    if not packages:
        return set()
    files = {SUMS, Path(__file__)}
    for package in packages:
        files.update(VENDOR / name for name in checksums() if name.startswith(package + "/"))
        files.add(VENDOR / "patches" / (package + ".diff"))
    return files


def prepare(package, work):
    """Create an isolated source tree. No patched files survive a verification."""
    if package not in (JPEG, ZLIB, MAD):
        raise ValueError(f"unknown library {package}")
    path = work / package
    path.mkdir()
    patch = f"patches/{package}.diff"
    hashes = checksums()
    for name in [patch, *(p for p in hashes if p.startswith(package + "/"))]:
        data = (VENDOR / name).read_bytes()
        if hashlib.sha256(data).hexdigest() != hashes[name]:
            raise ValueError(f"library checksum mismatch for {name}")
        if name == patch:
            diff = data
        else:
            target = work / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
    if package == JPEG:
        (path / "jconfig.h").write_bytes((path / "jconfig.vc").read_bytes())
    # Keep git apply out of the parent checkout, including when work lives in build/.
    env = dict(os.environ, GIT_CEILING_DIRECTORIES=str(work.resolve()))
    for key in ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"):
        env.pop(key, None)
    applied = subprocess.run(["git", "apply", "--no-index", "--whitespace=nowarn", "-"],
                             input=diff, cwd=path, env=env, capture_output=True)
    if applied.returncode:
        raise ValueError(f"cannot apply {patch}: " + applied.stderr.decode(errors="replace"))
    return path


def flags(package, filename):
    result = ["/O2", "/Ob1", "/Gy", "/Z7", "/W3"]
    if package == JPEG:
        # update_box at 465650 uses the C++ optimizer. The IJG header
        # retains C linkage for the external quantization entry point.
        language = "/TP" if filename == "jquant2.c" else "/TC"
        return result + [language, "/arch:SSE", "/DJDCT_DEFAULT=JDCT_IFAST"]
    if package == ZLIB:
        language = "/TP" if filename in ("deflate.c", "inftrees.c", "trees.c") else "/TC"
        return result + [language, "/arch:SSE", "/GR", "/EHsc"]
    if package == MAD:
        return result + ["/TC", "/DNDEBUG", "/DWIN32", "/D_MBCS", "/D_LIB",
                         "/DHAVE_CONFIG_H", "/DASO_ZEROCHECK", MAD_FPM]
    raise ValueError(f"unknown library {package}")


def client_flags(unit):
    return [MAD_FPM, "/DSIZEOF_INT=4"] if MAD in CLIENTS.get(unit, ()) else []
