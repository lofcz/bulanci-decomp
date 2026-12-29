"""Independent checks for the block-indexed streams exercised by script_vm.py."""

import random
import struct
import zlib

BLOCK_SIZE = 32768


def sample():
    """Include a compressed block, a raw block, and a partial final block."""
    return b"ab" * (BLOCK_SIZE // 2) + random.Random(11).randbytes(BLOCK_SIZE) + b"test " * 31


def write_lengths():
    # The 15- and 16-byte prefixes both compress to 12 bytes. The writer
    # stores the first raw at exactly 80% and compresses the second at 75%.
    return [0, 1, 15, 16, BLOCK_SIZE - 1, BLOCK_SIZE, BLOCK_SIZE + 1, 2 * BLOCK_SIZE, len(sample())]


def decode(archive):
    magic, index = struct.unpack_from("<4sQ", archive)
    if magic != b"GZIP":
        raise ValueError("bad GZIP header")
    size, length = struct.unpack_from("<QI", archive, index)
    directory = zlib.decompress(archive[index + 12:index + 12 + length])
    offsets = [entry for entry, in struct.iter_unpack("<Q", directory)]
    if offsets[0] != 12 or offsets[-1] != index:
        raise ValueError("bad GZIP offsets")
    chunks = []
    for i, (start, end) in enumerate(zip(offsets, offsets[1:])):
        chunk = archive[start:end]
        expected = min(BLOCK_SIZE, size - i * BLOCK_SIZE)
        if len(chunk) != expected:
            chunk = zlib.decompress(chunk)
        if len(chunk) != expected:
            raise ValueError(f"bad GZIP block {i}")
        chunks.append(chunk)
    if sum(map(len, chunks)) != size:
        raise ValueError("incorrect GZIP payload size")
    return chunks, index


def encode(data):
    archive = bytearray(struct.pack("<4sQ", b"GZIP", 0))
    offsets = [len(archive)]
    if not data:
        # Closing the writer finalizes its current block even when empty.
        offsets.append(len(archive))
    for index in range(0, len(data), BLOCK_SIZE):
        source = data[index:index + BLOCK_SIZE]
        compressed = zlib.compress(source, 9)
        archive.extend(compressed if len(compressed) * 100 < len(source) * 80 else source)
        offsets.append(len(archive))
    struct.pack_into("<Q", archive, 4, len(archive))
    table = zlib.compress(b"".join(struct.pack("<Q", offset) for offset in offsets), 9)
    archive.extend(struct.pack("<QI", len(data), len(table)))
    archive.extend(table)
    return archive


def archive_offset(exe):
    # CBulanci::OpenPackStream scans the first million words, 1024 words per step.
    return next(i for i in range(0, min(len(exe), 4000000), 4096) if exe[i:i + 4] == b"GZIP")


def level_metadata(payload, language):
    """Read the literal global assignments in a shipped level's first export."""
    size, exports, globals_count = struct.unpack_from("<III", payload)
    if not exports or globals_count < 3 or len(payload) != 12 + size + 4 * exports:
        raise ValueError("invalid level script")
    pc, = struct.unpack_from("<I", payload, 12 + size)
    code = payload[12:12 + size]
    values = {}
    pc += 1  # local count
    while pc < len(code):
        instruction = code[pc]
        if instruction == 11:
            slot, expression = code[pc + 1:pc + 3]
            pc += 3
            if expression == 0:
                values[slot], = struct.unpack_from("<i", code, pc)
                pc += 4
            elif expression == 27:
                units = []
                while True:
                    unit, = struct.unpack_from("<H", code, pc)
                    pc += 2
                    units.append(unit)
                    if not unit:
                        break
                values[slot] = units
            else:
                raise ValueError("nonliteral level metadata")
        elif instruction == 18 and code[pc + 1:pc + 4] == bytes([3, 0, 0]):
            # Compare argument zero with an integer literal.
            value, target = struct.unpack_from("<iI", code, pc + 4)
            if target <= pc:
                raise ValueError("unexpected loop in level metadata")
            pc = target if value == language else pc + 12
        elif instruction == 17 and code[pc + 1] == 0:
            result, = struct.unpack_from("<i", code, pc + 2)
            return [result, values[1], *values[0], *values[2]]
        else:
            raise ValueError(f"unknown level metadata instruction {instruction} at {pc}")
    raise ValueError("level metadata has no return")


def level_checks(data, label):
    count, = struct.unpack_from("<I", data)
    position = 8 + count * 24
    for _, key, class_id, offset, length in struct.iter_unpack("<IIIQI", data[8:position]):
        if class_id != 0x7ea:
            continue
        start = position + offset
        if struct.unpack_from("<I", data, start)[0] != class_id:
            raise ValueError(f"{label} level {key:#x} has the wrong resource type")
        payload = data[start + 4:start + 4 + length]
        for language in (0, 1):
            values = level_metadata(payload, language)
            yield f"{label} level {key:#x} language {language}", None, [key, language, *values]


def expected(exe, packs=()):
    origin = archive_offset(exe)
    blocks, index = decode(exe[origin:])
    data = b"".join(blocks)
    count = struct.unpack_from("<I", data)[0]
    position = 8 + count * 24
    keys = [key for _, key, _, _, _ in struct.iter_unpack("<IIIQI", data[8:position])]
    size = len(data)
    read = [2, size, 0, 2, count, position, keys[0], keys[-1], 1, zlib.adler32(data[32752:32816]),
            32816, position, zlib.adler32(data[-64:]), size, zlib.adler32(data), size, index, 1]
    clone = [1, 0, size, zlib.adler32(data[65504:65568]), 65568,
             zlib.adler32(data[65440:65504]), 65504]
    checks = [("embedded GZIP archive", None, read),
              ("embedded GZIP blocks", None, list(map(zlib.adler32, blocks))),
              ("GZIP clone after parent release", None, clone)]
    checks.extend(level_checks(data, "embedded"))
    data = sample()
    for length in write_lengths():
        payload = data[:length]
        encoded = encode(payload)
        write = [2, length, length, 1, len(encoded), zlib.adler32(encoded), zlib.adler32(payload), length, 1]
        checks.append((f"GZIP writer {length}", None, write))
    for pack in packs:
        blocks, _ = decode(pack.read_bytes())
        checks.extend(level_checks(b"".join(blocks), pack.name))
    return checks


AGENT = """
function gzipChecks(archiveOffset, writeLengths, packs) {
    const adler = new NativeFunction(at(0x471120), 'uint', ['uint', 'pointer', 'uint']);
    const assign = method(0x42d510, 'pointer', 'pointer');
    const fileOpen = method(0x433750, 'void', 'pointer', 'uint');
    const fileRead = method(0x433400, 'void', 'pointer', 'uint');
    const fileSize = method(0x433660, 'int64');
    const fileSeek = method(0x433560, 'void', 'int64', 'int');
    const fileTell = method(0x4336c0, 'int64');
    const open = method(0x435960, 'void', 'pointer', 'bool');
    const clone = method(0x435ba0, 'pointer');
    const read = method(0x435220, 'void', 'pointer', 'uint');
    const write = method(0x4352e0, 'void', 'pointer', 'uint');
    const tell = method(0x435390, 'int64');
    const size = method(0x435360, 'int64');
    const seek = method(0x4353c0, 'void', 'int64', 'int');
    const close = method(0x409030, 'void');
    const dispose = method(0x4098a0, 'void');
    const memoryOpen = method(0x409170, 'void', 'int', 'int');
    const memoryClose = method(0x409270, 'void');
    const memorySize = method(0x409220, 'int64');
    const memorySeek = method(0x430980, 'void', 'int64', 'int');
    const buffer = method(0x430a70, 'pointer');
    function fileName(path) {
        const name = Memory.alloc(4).writePointer(NULL);
        assign(name, Memory.allocUtf16String(path));
        return name.readPointer();
    }
    function source(path) {
        const file = factory(3);
        fileOpen(file, fileName(path), 0x11);
        return file;
    }
    function checkLevels(provider) {
        const releaseLevel = method(0x4216c0, 'void');
        const argument = Memory.alloc(4);
        const levels = [];
        for (let i = 0; i < getCount(provider); ++i) {
            const info = getEntry(provider, i);
            if (info.add(12).readU32() !== 0x7ea) continue;
            const key = info.add(8).readU32();
            const script = getResource(provider, key, NULL);
            for (const language of [0, 1]) {
                argument.writeS32(language);
                const result = invoke(script, 0, 1, argument);
                const row = [key, language, result, getGlobal(script, 1)];
                for (const slot of [0, 2]) {
                    const text = ptr(getGlobal(script, slot) >>> 0).readUtf16String();
                    for (let j = 0; j < text.length; ++j) row.push(text.charCodeAt(j));
                    row.push(0);
                }
                levels.push(row);
            }
            releaseLevel(script);
            if (!info.add(20).readPointer().isNull()) throw Error('retained level script ' + key);
        }
        return levels;
    }
    function externalLevels(path) {
        const openPack = method(0x401d80, 'pointer', 'pointer', 'int', 'int');
        const releasePack = method(0x4018f0, 'void');
        const provider = openPack(at(0x4b3b88).readPointer(), fileName(path), 0, 0);
        if (provider.isNull()) throw Error('rejected level pack ' + path);
        try {
            return checkLevels(provider);
        } finally {
            releasePack(provider);
        }
    }
    function readArchive() {
        const file = source('bulanci.exe');
        const stream = file.add(12);
        const gzip = Memory.alloc(0x48);
        const reader = gzip.add(12);
        fileSeek(stream, int64(archiveOffset), 0);
        open(gzip, stream, 0);
        const length = size(reader).toNumber();
        const trace = [file.add(8).readS32(), length, tell(reader).toNumber()];
        const storage = Memory.alloc(0x60);
        openStorage(storage, reader);
        const provider = storage.add(4);
        const count = getCount(provider);
        const key = index => getEntry(provider, index).add(8).readU32();
        trace.push(gzip.add(8).readS32(), count, tell(reader).toNumber(), key(0), key(count - 1));
        for (let i = 0; i < count; ++i)
            if (!getInfo(provider, key(i)).equals(getEntry(provider, i)))
                throw Error('resource lookup mismatch at ' + i);
        closeStorage(storage);
        const copy = clone(gzip.add(20));
        const other = copy.add(12);
        const sample = Memory.alloc(64);
        seek(other, int64(32752), 0);
        read(other, sample, 64);
        trace.push(gzip.add(8).readS32(), adler(1, sample, 64), tell(other).toNumber(), tell(reader).toNumber());
        seek(other, int64(64), 2);
        read(other, sample, 64);
        trace.push(adler(1, sample, 64), tell(other).toNumber());
        const survivor = clone(copy.add(20));
        seek(reader, int64(0), 0);
        const decoded = Memory.alloc(length);
        read(reader, decoded, length);
        // Linked and reference executables place the same pack at different offsets.
        trace.push(adler(1, decoded, length), tell(reader).toNumber(), fileTell(stream).toNumber() - archiveOffset);
        const blocks = [];
        for (let i = 0; i < length; i += 32768)
            blocks.push(adler(1, decoded.add(i), Math.min(32768, length - i)));
        release(copy);
        dispose(gzip);
        trace.push(file.add(8).readS32());
        release(file);
        const last = survivor.add(12);
        const independent = [survivor.add(8).readS32(), tell(last).toNumber(), size(last).toNumber()];
        seek(last, int64(65536 - 32), 1);
        read(last, sample, 64);
        independent.push(adler(1, sample, 64), tell(last).toNumber());
        seek(last, int64(-128), 1);
        read(last, sample, 64);
        independent.push(adler(1, sample, 64), tell(last).toNumber());
        seek(last, int64(0), 0);
        openStorage(storage, last);
        const levels = checkLevels(provider);
        closeStorage(storage);
        release(survivor);
        return [trace, blocks, independent, ...levels];
    }
    function writeArchive(data, length) {
        const memory = Memory.alloc(0x2c);
        memoryOpen(memory, 0x1000, 0x800);
        const backing = memory.add(12);
        const refs = memory.add(8);
        const gzip = Memory.alloc(0x48);
        const output = gzip.add(12);
        open(gzip, backing, 1);
        write(output, data, Math.min(17, length));
        if (length > 17) write(output, data.add(17), length - 17);
        const trace = [refs.readS32(), tell(output).toNumber(), size(output).toNumber()];
        close(output);
        const written = memorySize(backing).toNumber();
        trace.push(refs.readS32(), written, adler(1, buffer(memory), written));
        dispose(gzip);
        memorySeek(backing, int64(0), 0);
        open(gzip, backing, 0);
        const decoded = Memory.alloc(Math.max(1, length));
        read(output, decoded, length);
        const original = new Uint8Array(data.readByteArray(length));
        const result = new Uint8Array(decoded.readByteArray(length));
        for (let i = 0; i < length; ++i)
            if (result[i] !== original[i]) throw Error('GZIP round trip mismatch at ' + i);
        trace.push(adler(1, decoded, length), tell(output).toNumber());
        dispose(gzip);
        trace.push(refs.readS32());
        memoryClose(memory);
        return trace;
    }
    const file = source('sample.bin');
    const stream = file.add(12);
    const length = fileSize(stream).toNumber();
    const data = Memory.alloc(length);
    fileRead(stream, data, length);
    release(file);
    if (Math.max(...writeLengths) > length) throw Error('short GZIP sample file');
    const checks = [...readArchive(), ...writeLengths.map(size => writeArchive(data, size))];
    for (const path of packs) checks.push(...externalLevels(path));
    return checks;
}
"""
