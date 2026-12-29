"""Read VC8 x86 exception metadata by preferred VA. No code decoding or binding."""
import re
import struct
from pathlib import Path

MAX_ENTRIES = 1 << 16


class InvalidFuncInfo(ValueError):
    pass


class PEReader:
    def __init__(self, source):
        data = bytes(source) if isinstance(source, (bytes, bytearray, memoryview)) else Path(source).read_bytes()
        self.data = data
        if data[:2] != b'MZ' or len(data) < 64:
            raise InvalidFuncInfo('expected DOS header')
        off, = struct.unpack_from('<I', data, 60)
        if off + 24 > len(data) or data[off:off+4] != b'PE\0\0':
            raise InvalidFuncInfo('expected PE header')
        machine, count, size = struct.unpack_from('<HH12xH', data, off+4)
        opt = off+24
        if machine != 0x14c or size < 32 or opt + size + 40*count > len(data) or data[opt:opt+2] != b'\x0b\x01':
            raise InvalidFuncInfo('expected i386 PE32 section table')
        base, = struct.unpack_from('<I', data, opt+28)
        self.sections = []
        for i in range(count):
            pos = opt+size+40*i
            length, rva, raw_size, ptr, flags = struct.unpack_from('<IIII12xI', data, pos+8)
            start, span = base+rva, min(length or raw_size, raw_size)
            if ptr+span > len(data) or start+span > 1 << 32:
                raise InvalidFuncInfo('section overrun')
            if span:
                self.sections.append((start, start+span, ptr, flags))
        self.sections.sort()
        if any(a[1] > b[0] for a, b in zip(self.sections, self.sections[1:])):
            raise InvalidFuncInfo('overlapping sections')

    def read(self, va, size, code=False):
        for start, end, ptr, flags in self.sections:
            if start <= va and 0 < size <= end-va:
                if bool(flags & 0x20000000) != code:
                    raise InvalidFuncInfo(f'wrong section permissions at {va:#x}')
                offset = ptr+va-start
                return self.data[offset:offset+size]
        raise InvalidFuncInfo(f'unmapped VA {va:#x} size {size}')

    def __call__(self, va, size):
        return self.read(va, size)


def parse_func_info(pe, va):
    """Read from a PE path, image bytes, PEReader or callable(va, size).

    Custom callables must enforce their own section permissions.
    All addresses are absolute x86 VAs. No handler owner is inferred.
    """
    reader = pe if callable(pe) else PEReader(pe)
    ranges = []

    def fetch(addr, size, code=False):
        if not (0 < addr < 1 << 32 and 0 < size <= (1 << 32)-addr):
            raise InvalidFuncInfo('invalid address range')
        try:
            data = reader.read(addr, size, code) if isinstance(reader, PEReader) else reader(addr, size)
        except (IndexError, KeyError, struct.error) as error:
            raise InvalidFuncInfo(f'invalid reference at {addr:#x}') from error
        if data is None or len(data) != size:
            raise InvalidFuncInfo(f'short read at {addr:#x}')
        return data

    def table(addr, count, fmt, label):
        if count < 0 or count > MAX_ENTRIES or bool(count) != bool(addr) or addr % 4:
            raise InvalidFuncInfo(f'invalid {label} pointer/count')
        if not count:
            return []
        layout = struct.Struct('<'+fmt)
        size = layout.size*count
        data = fetch(addr, size)
        ranges.append((addr, addr+size, label))
        return [(addr+i*layout.size, *row) for i, row in enumerate(layout.iter_unpack(data))]

    fields = ('va', 'magic', 'maxState', 'pUnwindMap', 'nTryBlocks', 'pTryBlockMap',
              'nIPMapEntries', 'pIPtoStateMap', 'pESTypeList', 'EHFlags')
    info = dict(zip(fields, table(va, 1, 'IiIIIIIII', 'FuncInfo')[0]))
    if (info['magic'] & 0x1fffffff) != 0x19930522:
        raise InvalidFuncInfo('expected VC8 FuncInfo magic')
    states = info['maxState']
    if not 0 <= states <= MAX_ENTRIES or info['nTryBlocks'] > states:
        raise InvalidFuncInfo('invalid state or try count')
    unwinds, tries, ips = [], [], []
    for pos, target, action in table(info['pUnwindMap'], states, 'iI', 'unwindMap'):
        if not -1 <= target < len(unwinds):
            raise InvalidFuncInfo(f'invalid unwind state at {pos:#x}')
        if action:
            fetch(action, 1, True)
        unwinds.append({'va': pos, 'toState': target, 'action': action})

    remaining_handlers = MAX_ENTRIES

    def handlers(ptr, count, spec=False):
        nonlocal remaining_handlers
        if not 0 <= count <= remaining_handlers:
            raise InvalidFuncInfo('excessive handler count')
        remaining_handlers -= count
        result = []
        for pos, attrs, typ, disp, address in table(ptr, count, 'IIiI', 'types' if spec else 'handlers'):
            if typ:
                if typ % 4:
                    raise InvalidFuncInfo('unaligned type descriptor')
                fetch(typ, 9)
            if not spec or address:
                fetch(address, 1, True)
            result.append({'va': pos, 'adjectives': attrs, 'pType': typ,
                               'dispCatchObj': disp, 'addressOfHandler': address})
        return result

    for pos, low, high, last, count, ptr in table(info['pTryBlockMap'], info['nTryBlocks'], 'iiiiI', 'tryMap'):
        if not (0 <= low <= high < last < states and count > 0):
            raise InvalidFuncInfo(f'invalid try states at {pos:#x}')
        tries.append({'va': pos, 'tryLow': low, 'tryHigh': high, 'catchHigh': last,
                          'nCatches': count, 'pHandlerArray': ptr, 'handlers': handlers(ptr, count)})
    for pos, ip, state in table(info['pIPtoStateMap'], info['nIPMapEntries'], 'Ii', 'ipMap'):
        if not -1 <= state < states or (ips and ip <= ips[-1]['ip']):
            raise InvalidFuncInfo(f'invalid IP map at {pos:#x}')
        fetch(ip, 1, True)
        ips.append({'va': pos, 'ip': ip, 'state': state})
    spec = None
    if info['pESTypeList']:
        pos, count, ptr = table(info['pESTypeList'], 1, 'iI', 'ESTypeList')[0]
        spec = {'va': pos, 'nCount': count, 'pTypeArray': ptr, 'types': handlers(ptr, count, True)}
    ranges.sort()
    for prev, cur in zip(ranges, ranges[1:]):
        if prev[1] > cur[0] and prev != cur:
            raise InvalidFuncInfo(f'overlap: {prev[2]} and {cur[2]}')
    info.update(unwindMap=unwinds, tryMap=tries, ipMap=ips, esTypeList=spec)
    return info


def iter_func_infos(pe):
    """Yield structurally valid candidates in non-executable initialized data.
    Candidate membership alone is not evidence that a specific unit uses it.
    """
    reader = pe if isinstance(pe, PEReader) else PEReader(pe)
    for start, end, ptr, flags in reader.sections:
        if flags & 0x20000000 or not flags & 0x40:
            continue
        for match in re.finditer(rb'\x22\x05\x93[\x19\x39\x59\x79\x99\xb9\xd9\xf9]', reader.data[ptr:ptr+end-start]):
            addr = start + match.start()
            if addr % 4:
                continue
            try:
                yield parse_func_info(reader, addr)
            except InvalidFuncInfo:
                continue
