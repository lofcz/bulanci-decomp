"""Verify the VC8 runtime helpers called by x86 C++ exception handlers."""

import hashlib
from struct import unpack_from

import match_leaf as leaf
import verify_crt

from .funcinfo import PEReader


def archive_helpers(reserved=()):
    """Verify whole archive members, including throw templates and SEH data."""
    wanted = {"??2@YAPAXI@Z", "??3@YAXPAX@Z", "__CxxThrowException@8",
              "??_M@YGXPAXIHP6EX0@Z@Z", "_free"}
    records = verify_crt.load_records()
    members = {r["member"] for r in records if r["symbol"] in wanted}
    report = verify_crt.verify_all(
        reserved=reserved, records=[r for r in records if r["member"] in members]
    )
    if report["summary"]["excluded"]:
        raise ValueError("overlapping EH runtime member")
    verified = {}
    for section in report["sections"]:
        name = section["symbol"]
        if name not in wanted:
            continue
        if name in verified or section["kind"] != "code" or section["symbol_offset"]:
            raise ValueError("invalid CRT helper " + name)
        verified[name] = section["va"]
    if verified.keys() != wanted:
        raise ValueError("missing CRT helper")
    return verified

_HANDLERS = {
    '___CxxFrameHandler3': '_Globals::FID_conflict:___CxxFrameHandler3',
    '@__security_check_cookie@4': 'Runtime::MSVCRT::__security_check_cookie',
}
_EXTERNALS = {
    '___InternalCxxFrameHandler': 'Runtime::MSVCRT::___InternalCxxFrameHandler',
    '___report_gsfailure': 'Runtime::MSVCRT::___report_gsfailure',
}


def _mapping(lines):
    wanted = {name: symbol for symbol, name in {**_HANDLERS, **_EXTERNALS}.items()}
    entries = {}
    for line in lines:
        fields = line.split(';')
        if len(fields) < 2 or fields[1] not in wanted:
            continue
        symbol = wanted[fields[1]]
        if symbol in entries or len(fields) < 4:
            raise ValueError(f'ambiguous or invalid runtime mapping for {symbol}')
        va, size = (int(field, 0) for field in fields[2:4])
        leaf.original(va, size)  # Require file-backed executable ranges even for inputs.
        entries[symbol] = va, size
    missing = set(wanted.values()) - entries.keys()
    if missing:
        raise ValueError(f'missing runtime mappings: {sorted(missing)}')
    return entries


def _security_cookie(image):
    pe = PEReader(image)
    nt, = unpack_from('<I', image, 60)
    opt = nt + 24
    base, = unpack_from('<I', image, opt + 28)
    count, = unpack_from('<I', image, opt + 92)
    if count <= 10:
        raise ValueError('missing PE32 load configuration')
    rva, size = unpack_from('<II', image, opt + 96 + 10 * 8)
    config = pe.read(base + rva, size)
    if size < 64 or unpack_from('<I', config)[0] < 64:
        raise ValueError('missing PE32 SecurityCookie')
    address, = unpack_from('<I', config, 60)
    if not any(start <= address <= end - 4 and flags & 0x80000000
               for start, end, _, flags in pe.sections):
        raise ValueError('SecurityCookie outside writable data')
    return address


def _member(archive, offset):
    if archive[offset + 58:offset + 60] != b'`\n':
        raise ValueError('invalid VC8 library member')
    size = int(archive[offset + 48:offset + 58])
    return archive[offset + 60:offset + 60 + size]


def _objects(archive):
    # The first COFF linker member lists big-endian offsets by public symbol.
    if not archive.startswith(b'!<arch>\n/ '):
        raise ValueError('missing VC8 linker member')
    index = _member(archive, 8)
    count, = unpack_from('>I', index)
    names = index[4 + 4 * count:].split(b'\0')
    for symbol in _HANDLERS:
        key = symbol.encode('ascii')
        if names.count(key) != 1:
            raise ValueError(f'missing or ambiguous VC8 symbol {symbol}')
        offset, = unpack_from('>I', index, 4 + 4 * names.index(key))
        yield symbol, _member(archive, offset)


def verified_bindings():
    """Return only the cookie and complete, relocated VC8 handler matches."""
    mapping = leaf.ROOT / 'config/bulanci/mapping.csv'
    entries = _mapping(mapping.read_text().splitlines())
    archive = (leaf.MAIN_REPO_ROOT / 'tools/msvc8/Lib/libcmt.lib').read_bytes()
    if hashlib.sha256(archive).hexdigest() != 'b20711704d94d164b53000be4be4819b42c6025609adc1429c6949d2fd62714a':
        raise ValueError('unexpected VC8 runtime library')
    verified = {'___security_cookie': _security_cookie(leaf.reference_image())}
    inputs = {symbol: entries[symbol][0] for symbol in _EXTERNALS}
    inputs.update(verified)
    for symbol, obj in _objects(archive):
        va, size = entries[symbol]
        _, code = leaf.function(obj, va, symbol, inputs)
        if code != leaf.original(va, size):
            raise ValueError(f'VC8 runtime mismatch for {symbol}')
        verified[symbol] = va
    return verified
