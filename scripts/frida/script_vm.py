"""Compare VM programs and the embedded resource pack in VC8 and the supplied PE.

Run python scripts/frida/script_vm.py under Linux with the Wine / Frida
runtime described in trace_leaf.sh. Add --native after running build_game.py
to include the linked game and resolve its entry points from bulanci.map.
"""

import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import threading

sys.path.insert(0, str(Path(__file__).parent))
import gzip_stream


ROOT = Path(__file__).resolve().parents[2]
ARGS = [17, -5, 9]
SEED = 0xc0ffee
MARKER = 0x12481632
ENTRY = 4
STREAM_BYTES = list(range(11, 23))
STREAM_CASES = [(2, 9, 4, -1), (1, -1, 2, 3), (0, 20, 8, 10)]
# A null object, a CDSResInfo and its stream-backed subclass. The latter
# inherits IDSStreamable registration and carries a 64-bit offset.
OBJECT_BYTES = list(struct.pack("<IIIIIIIQI", 0, 0x58, 123, 59, 0x5a, 456, 90, 0x100000005, 1234))


def word(number):
    return struct.pack("<i", number)


def op(number, *fields):
    return bytes([number]) + b"".join(fields)


def integer(number):
    return op(0, word(number))


def ret(expression):
    return op(17, expression)


def programs():
    """Yield named cases with an independent result and expected global."""
    for name, opcode, left, right, expected in [
        ("constant random interval", 1, -3, -3, -3),
        ("add", 4, 17, -5, 12),
        ("subtract", 5, 2, 9, -7),
        ("multiply", 6, 12, -3, -36),
        ("truncate signed division", 7, -13, 3, -4),
        ("minimum", 9, 0, -4, -4),
        ("maximum", 10, 0, -4, 0),
        ("logical right shift", 31, -8, 2, 1073741822),
        ("left shift", 32, 7, 4, 112),
        ("bitwise and", 33, 13, 6, 4),
        ("bitwise or", 34, 13, 6, 15),
    ]:
        yield name, op(0, ret(op(opcode, integer(left), integer(right)))), expected, -777
    # This VC8 seed gives 16808, 6449, 648 and 31394. The last two draws
    # reach both endpoints of the inclusive signed interval.
    draw = op(1, integer(-7), integer(7))
    for skipped, first, second in [(0, 0, -5), (2, -7, 7)]:
        save_draw = op(11, bytes([0]), draw)
        yield f"random pair after {skipped}", op(0, draw * skipped, save_draw, ret(draw)), second, first
    for upper, lower, value, expected in [(7, 2, 8, 7), (7, 2, -3, 2), (7, 2, 5, 5), (2, 7, 3, 7)]:
        expression = op(8, integer(upper), integer(lower), integer(value))
        yield f"clamp {upper} {lower} {value}", op(0, ret(expression)), expected, -777
    yield "complement", op(0, ret(op(35, integer(7)))), -8, -777
    yield "negate", op(0, ret(op(36, integer(7)))), -7, -777
    local = op(3, bytes([0]))
    store = op(12, bytes([0]), op(16, integer(1)))
    save = op(11, bytes([0]), op(4, local, op(15)))
    yield "locals args globals", op(1, store, save, ret(op(2, bytes([0])))), -2, -2
    # A nested call returns to the outer expression and restores its frame.
    inner = op(0, ret(op(5, op(16, integer(0)), op(16, integer(1)))))
    def invoke(address):
        return op(14, word(address), bytes([2]), integer(19), integer(6))

    def outer(address):
        save_result = op(12, bytes([1]), invoke(address))
        return op(2, store, save_result, ret(op(4, op(3, bytes([1])), local)))

    yield "nested call", outer(ENTRY + len(outer(0))) + inner, 8, -777
    # A nested Run clears the return flag even when the caller set it
    # immediately before evaluating a return expression.
    fallback = ret(integer(91))
    address = ENTRY + 1 + len(ret(invoke(0))) + len(fallback)
    yield "nested return flag", op(0, ret(invoke(address)), fallback, inner), 91, -777
    literal = op(27, "Ž🙂Z\0".encode("utf-16le"))
    yield "UTF-16 length", op(0, ret(op(29, literal))), 4, -777
    yield "null string", op(0, ret(op(29, integer(0)))), 0, -777
    yield "character", op(0, ret(op(30, literal, integer(3)))), ord("Z"), -777
    duplicate = op(12, bytes([0]), op(26, literal))
    length = op(11, bytes([0]), op(29, local))
    yield "duplicate and free", op(1, duplicate, length, ret(op(28, local))), 0, 4
    for text, description in [(integer(0), "null"), (op(27, bytes(2)), "empty")]:
        duplicate = op(12, bytes([0]), op(26, text))
        code = op(1, duplicate, length, ret(op(28, local)))
        yield f"duplicate and free {description}", code, 0, 0
    create = op(12, bytes([0]), op(37, integer(2), integer(4)))
    write = op(39, local, integer(0x1234ABCD), integer(4))
    seek = op(41, local, integer(1))
    for name, expression, expected in [
        ("grow and read", op(40, seek, integer(2)), 0x34AB),
        ("truncate position", op(43, op(42, local, integer(2))), 2),
        ("truncate at cursor", op(44, op(42, seek, integer(-1))), 1),
        ("length after write", op(44, local), 4),
    ]:
        save_result = op(11, bytes([0]), expression)
        code = op(1, create, write, save_result, op(38, local), ret(op(2, bytes([0]))))
        yield name, code, expected, expected
    miss, hit = ret(integer(-1)), ret(integer(1))
    for code, comparison in enumerate([lambda x, y: x == y, lambda x, y: x < y,
                                       lambda x, y: x > y, lambda x, y: x <= y,
                                       lambda x, y: x >= y, lambda x, y: x != y], 18):
        for a, b in [(-1, -1), (-2, -1), (2, -1)]:
            branch = op(code, integer(a), integer(b))
            target = ENTRY + 1 + len(branch) + 4 + len(miss)
            body = op(0, branch, word(target), miss, hit)
            yield f"branch {code} {a} {b}", body, 1 if comparison(a, b) else -1, -777
    jump = op(13, word(ENTRY + 1 + 5 + len(miss)))
    yield "jump", op(0, jump, miss, hit), 1, -777
    for key, keys in [(5, [5, 17]), (17, [5, 17]), (-1, [5, 17]), (5, []), (5, [17, 5, 5])]:
        # Switch returns the first matching index and jumps to an absolute
        # bytecode address. Store the index independently of the jump target.
        switch = op(11, bytes([0]), op(24, integer(key), bytes([len(keys)])))
        first = ENTRY + 1 + len(switch) + 8 * len(keys) + len(miss)
        table = b"".join(word(k) + word(first + i * len(hit)) for i, k in enumerate(keys))
        body = op(0, switch, table, miss, *(ret(integer(i + 1)) for i in range(len(keys))))
        index = keys.index(key) if key in keys else -1
        yield f"switch {key} {keys}", body, index + 1 if index >= 0 else -1, index
    for key, entries, expected in [
        (3, [], -1),
        (8, [(7, 32), (-2, 6)], -1),
        (7, [(7, 32), (-2, 6)], 32),
        (-2, [(7, 32), (-2, 6)], 6),
        (7, [(7, 32), (-2, 6), (7, -17)], -17),
    ]:
        table = b"".join(word(k) + word(v) for k, v in entries)
        select = op(25, integer(key), bytes([len(entries)]), table)
        # A match still consumes the table before the next expression.
        body = op(0, ret(op(4, select, integer(3))))
        yield f"select {key} {entries}", body, expected + 3, -777


def packets():
    for name, body, result, state in programs():
        code = word(MARKER) + body
        data = struct.pack("<III", len(code), 1, 1) + code + word(ENTRY)
        if len(data) > 512:
            raise ValueError(f"{name} exceeds test packet size")
        yield name, data, [0, 0, result, state, MARKER]


def stream_cases():
    """Track offsets in both views, copied bytes, and source references."""
    for origin, limit, offset, length in STREAM_CASES:
        data = STREAM_BYTES.copy()
        boundary = min(limit, len(data)) if limit >= 0 else len(data)
        size = boundary - origin
        trace = [2, size, origin, *data[origin:origin + 2]]
        data[origin + 3] = 0xab
        trace.extend([4, origin + 4, 0xab])
        # End-relative seeks use the filter size as an absolute cursor.
        cursor = size - 1
        if limit < 0:
            data = data[:cursor]
            boundary = cursor
        trace.extend([cursor - origin, cursor, len(data)])
        copied = data[origin + offset:boundary]
        if length >= 0:
            copied = copied[:length]
        trace.extend([len(copied), 0, *copied])
        end = offset + len(copied)
        trace.extend([end, origin + end, 1, 0x20, 1])
        yield f"filter {origin} {limit} slice {offset} {length}", None, trace


def storage_case():
    """Two signatures with the same key straddle the flags format change."""
    def text(value):
        data = value.encode("utf-16le")
        return word(len(data) // 2) + data

    def entry(key, offset, data):
        return struct.pack("<IIIQI", 0x5a, key, 0x5e, offset, len(data) - 4)

    legacy = (2002 << 11) | (3 << 6) | 12
    current = legacy + 1
    first = word(0x5e) + word(legacy) + text("") + text("legacy")
    second = word(0x5e) + word(current) + text("Příliš") + text("🙂") + bytes([0xa5])
    # Store payloads in a different order than the directory to exercise
    # both forward and backward seeks relative to the end of the directory.
    directory = (word(3) + word(8) + entry(42, len(second), first)
                 + entry(42, 0, second) + entry(99, len(second) + len(first), first))
    data = directory + second + first + first
    after_first = len(directory) + len(second) + len(first)
    trace = [3, 2, len(directory), 1, 1, legacy, after_first, 1, 1, 1, 1,
             1, 2, 1, after_first, 1, 1, 1, current, len(directory) + len(second),
             1, 1, 1, 1, 1, *second]
    return "resource storage and retention", list(data), trace


def fixture(work, cases, packs):
    import match_leaf as leaf
    lines = [f"const uint seed = {SEED};", "int arguments[] = {" + ",".join(map(str, ARGS)) + "};",
             "const TestCase cases[] = {"]
    for _, data, _ in cases:
        lines.append("{%d, {%s}}," % (len(data), ",".join(map(str, data))))
    lines.extend(["};", "const uchar streamBytes[] = {" + ",".join(map(str, STREAM_BYTES)) + "};",
                  "const StreamCase streamCases[] = {"])
    for test in STREAM_CASES:
        lines.append("{" + ",".join(map(str, test)) + "},")
    lines.extend(["};", "const uchar objectBytes[] = {" + ",".join(map(str, OBJECT_BYTES)) + "};",
                  "const uchar storageBytes[] = {" + ",".join(map(str, storage_case()[1])) + "};"])
    lines.append(f"const int archiveOffset = {gzip_stream.archive_offset(leaf.reference_image())};")
    lines.append("const uint writeLengths[] = {" + ",".join(map(str, gzip_stream.write_lengths())) + "};")
    lines.append("const wchar_t* const levelPacks[] = {")
    lines.extend("L" + json.dumps(path) + "," for path in packs)
    lines.append("0};")
    (work / "vm_cases.h").write_text("\n".join(lines))
    source = work / "script_vm.cpp"
    shutil.copyfile(Path(__file__).with_suffix(".cpp"), source)
    engine = ROOT / "src/bulanci"
    units = [source, Path(__file__).with_name("gzip_stream.cpp")]
    units.extend(engine / (unit + ".cpp") for unit in (
        "CDSScript", "CDSEasyMemStream", "IDSStream", "CDSClassRegistry", "CDSObject", "CDSFilterStream",
        "CDSResInfo", "CDSStrmResInfo", "CDSResourceSign", "CDate", "CDSStreamStorage", "CDsString",
        "CDSCollection", "CDSChain", "CDSChained", "CDSSafeStream", "CDSSafeStreamInfo", "CDSStrmStgLoadingInfo",
        "CDSFileStream", "ATL", "ATLThreadACP", "IDSInterface", "IDSResource", "IDSStorage",
        "CDSException", "CDSStreamException", "CDSSimpleException", "CDSResourceException", "CDSApiException",
        "CDSStaticTexts", "GameTexts", "CDSGZipStream", "CDSGZipStreamData",
    ))
    units.extend(sorted((ROOT / "third_party/zlib-1.1.3").glob("*.c")))

    def compile_unit(unit):
        output = work / (unit.stem + ".obj")
        output.write_bytes(leaf.compile_unit(unit))
        return leaf.winpath(output)

    with ThreadPoolExecutor(max_workers=3) as pool:
        objects = list(pool.map(compile_unit, units))
    vc = leaf.MAIN_REPO_ROOT / "tools/msvc8"
    exe = work / "script_vm.exe"
    subprocess.run(["wine", str(vc / "Bin/link.exe"), "/nologo", "/opt:ref",
                    "/subsystem:console", "/libpath:" + leaf.winpath(vc / "Lib"),
                    "/libpath:" + leaf.winpath(vc / "PlatformSDK/Lib"),
                    "/out:" + leaf.winpath(exe), *objects,
                    "kernel32.lib", leaf.winpath(vc / "PlatformSDK/Lib/User32.Lib")], cwd=work, check=True)
    result = subprocess.check_output(["wine", str(exe)], cwd=work, timeout=30)
    return [list(map(int, row.split())) for row in result.splitlines()]


AGENT = """
const {inputs, args, seed, streamBytes, streamCases, objectBytes, storageBytes,
       archiveOffset, writeLengths, packs, locations} = OPTIONS;
if (Process.arch !== 'ia32') throw Error('expected x86');
const at = va => Process.mainModule.base.add((locations ? locations[va] : va) - 0x400000);
function method(va, ret, ...parameters) {
    return new NativeFunction(at(va), ret, ['pointer', ...parameters],
                              {abi: 'thiscall', traps: 'none'});
}
const init = method(0x438390, 'void');
const dispose = method(0x438400, 'void');
const deserialize = method(0x438e40, 'void', 'pointer');
const setGlobal = method(0x4382f0, 'void', 'int', 'int');
const getGlobal = method(0x4382e0, 'int', 'int');
const read = method(0x438350, 'int');
const invoke = method(0x438c40, 'int', 'int', 'int', 'pointer');
const srand = new NativeFunction(at(0x4477df), 'void', ['uint']);
const open = method(0x409170, 'void', 'int', 'int');
const buffer = method(0x430a70, 'pointer');
const resize = method(0x4309f0, 'void', 'int64');
const tell = method(0x409230, 'int64');
const close = method(0x409270, 'void');
function run(input) {
    const stream = Memory.alloc(0x2c);
    const script = Memory.alloc(0x430);
    const values = Memory.alloc(args.length * 4);
    args.forEach((value, i) => values.add(i * 4).writeS32(value));
    open(stream, input.length, 0);
    try {
        buffer(stream).writeByteArray(input);
        const idsStream = stream.add(12);
        resize(idsStream, int64(input.length));
        init(script);
        try {
            deserialize(script.add(4), idsStream);
            if (tell(idsStream).toNumber() !== input.length) throw Error('stream cursor mismatch');
            setGlobal(script, 0, -777);
            srand(seed);
            return [invoke(script, -1, 0, NULL), invoke(script, 1, 0, NULL),
                    invoke(script, 0, args.length, values), getGlobal(script, 0), read(script)];
        } finally { dispose(script); }
    } finally { close(stream); }
}
const factory = new NativeFunction(at(0x42ef00), 'pointer', ['uint']);
const release = method(0x401660, 'void');
const allocate = method(0x430d60, 'void', 'int', 'int');
const write = method(0x4308c0, 'void', 'pointer', 'uint');
const size = method(0x409220, 'int64');
const bind = method(0x430ca0, 'void', 'pointer', 'int64', 'int64');
const filterSize = method(0x42ffa0, 'int64');
const filterTell = method(0x430090, 'int64');
const filterRead = method(0x430420, 'void', 'pointer', 'uint');
const filterWrite = method(0x430490, 'void', 'pointer', 'uint');
const filterSeek = method(0x430500, 'void', 'int64', 'int');
const filterResize = method(0x430d00, 'void', 'int64');
const slice = method(0x430e70, 'pointer', 'int64', 'int');
const filterClose = method(0x430c10, 'void');
function checkStream([origin, limit, offset, length]) {
    const data = Memory.alloc(streamBytes.length);
    data.writeByteArray(streamBytes);
    const source = factory(0x27);
    const filter = factory(9);
    const memory = source.add(12);
    const view = filter.add(12);
    const refs = source.add(8);
    allocate(source, 3, 4);
    write(memory, data, streamBytes.length);
    bind(filter, memory, int64(origin), int64(limit));
    const trace = [refs.readS32(), filterSize(view).toNumber(), tell(memory).toNumber()];
    filterRead(view, data, 2);
    trace.push(data.readU8(), data.add(1).readU8());
    filterSeek(view, int64(1), 1);
    data.writeU8(0xab);
    filterWrite(view, data, 1);
    trace.push(filterTell(view).toNumber(), tell(memory).toNumber(),
               buffer(source).add(origin + 3).readU8());
    filterSeek(view, int64(1), 2);
    if (limit < 0) filterResize(view, int64(-1));
    trace.push(filterTell(view).toNumber(), tell(memory).toNumber(), size(memory).toNumber());
    const copy = slice(view, int64(offset), length);
    const count = size(copy.add(12)).toNumber();
    trace.push(count, tell(copy.add(12)).toNumber());
    for (let i = 0; i < count; ++i) trace.push(buffer(copy).add(i).readU8());
    trace.push(filterTell(view).toNumber(), tell(memory).toNumber());
    filterClose(view);
    trace.push(refs.readS32(), view.add(4).readU32());
    release(filter);
    trace.push(refs.readS32());
    release(copy);
    release(source);
    return trace;
}
const readObject = method(0x42fd40, 'pointer');
const writeObject = method(0x42ff20, 'void', 'pointer');
const releaseInfo = method(0x4245c0, 'void');
function checkObjects() {
    const input = Memory.alloc(0x2c);
    const output = Memory.alloc(0x2c);
    const reader = input.add(12);
    const writer = output.add(12);
    open(input, objectBytes.length, 0);
    open(output, objectBytes.length, 0);
    try {
        buffer(input).writeByteArray(objectBytes);
        resize(reader, int64(objectBytes.length));
        while (tell(reader).toNumber() < objectBytes.length) {
            const object = readObject(reader);
            writeObject(writer, object);
            if (!object.isNull()) releaseInfo(object);
        }
        const trace = [tell(reader).toNumber()];
        const bytes = buffer(output);
        const count = size(writer).toNumber();
        for (let i = 0; i < count; ++i) trace.push(bytes.add(i).readU8());
        return trace;
    } finally {
        close(output);
        close(input);
    }
}
const initStorage = method(0x433df0, 'void');
const openStorage = method(0x401790, 'void', 'pointer');
const closeStorage = method(0x433e60, 'void');
const getInfo = method(0x401860, 'pointer', 'uint');
const getCount = method(0x4339c0, 'int');
const getEntry = method(0x4339d0, 'pointer', 'int');
const getResource = method(0x434110, 'pointer', 'uint', 'pointer');
const getResourceByIndex = method(0x434140, 'pointer', 'int', 'pointer');
const releaseSign = method(0x434610, 'void');
function checkStorage() {
    const input = Memory.alloc(0x2c);
    const output = Memory.alloc(0x2c);
    const reader = input.add(12);
    const writer = output.add(12);
    const alternate = Memory.alloc(0x60);
    const storage = Memory.alloc(0x60);
    const provider = storage.add(4);
    const other = alternate.add(4);
    const refs = input.add(8);
    const position = () => tell(reader).toNumber();
    open(input, storageBytes.length, 0);
    open(output, storageBytes.length, 0);
    initStorage(alternate);
    try {
        buffer(input).writeByteArray(storageBytes);
        resize(reader, int64(storageBytes.length));
        openStorage(storage, reader);
        const first = getInfo(provider, 42);
        const trace = [getCount(provider), refs.readS32(), position(),
                       +first.equals(getEntry(provider, 0)),
                       +getInfo(provider, 99).equals(getEntry(provider, 2))];
        const sign = getResource(provider, 42, NULL);
        const owner = first.add(16);
        const resource = first.add(20);
        const count = sign.add(20);
        trace.push(sign.add(24).readS32(), position(), count.readS32(),
                   +sign.add(12).readPointer().equals(first), +resource.readPointer().equals(sign),
                   +owner.readPointer().equals(provider));
        const again = getResourceByIndex(provider, 0, other);
        trace.push(+again.equals(sign), count.readS32(), +owner.readPointer().equals(provider), position());
        releaseSign(again);
        trace.push(count.readS32());
        releaseSign(sign);
        trace.push(+resource.readPointer().isNull(), +owner.readPointer().isNull());
        const retained = getResourceByIndex(provider, 1, other);
        const second = getEntry(provider, 1);
        trace.push(retained.add(24).readS32(), position(),
                   +retained.add(12).readPointer().equals(second), +second.add(16).readPointer().equals(other));
        closeStorage(storage);
        trace.push(refs.readS32(), +retained.add(12).readPointer().isNull(), retained.add(20).readS32());
        writeObject(writer, retained);
        releaseSign(retained);
        const bytes = buffer(output);
        const written = size(writer).toNumber();
        for (let i = 0; i < written; ++i) trace.push(bytes.add(i).readU8());
        return trace;
    } finally {
        closeStorage(alternate);
        close(output);
        close(input);
    }
}
// Wait for normal game startup to initialize its heap and type registry.
let started = false;
Interceptor.attach(at(0x438b30), {onEnter() {
    if (started) return;
    started = true;
    send(inputs.map(run).concat(streamCases.map(checkStream), [checkObjects(), checkStorage()],
                                gzipChecks(archiveOffset, writeLengths, packs)));
}});
Interceptor.flush();
"""


def linked_addresses(image, linker_map):
    import check_matches
    from eh.funcinfo import PEReader

    pe = PEReader(image)
    text = linker_map.read_text(encoding="latin1")
    header, = struct.unpack_from("<I", image, 60)
    timestamp, = struct.unpack_from("<I", image, header + 8)
    stamp = re.search(r"Timestamp is ([0-9a-fA-F]+)", text)
    if not stamp or int(stamp[1], 16) != timestamp:
        raise ValueError("the linker map and executable have different timestamps")
    # The script uses reference VAs. Resolve every probe and native call
    # through its decorated symbol, including the VC8 runtime's srand.
    symbols = {va: row["symbol"] for va, row in check_matches.submissions().items()}
    symbols[0x4477df] = "_srand"
    symbols[0x4b3b88] = "?dsApp@@3PAVCDSApp@@A"
    sites = {int(va, 16) for va in re.findall(r"(?:method|at)\((0x[0-9a-f]+)", AGENT + gzip_stream.AGENT)}
    mapped = {name: int(va, 16) for name, va in re.findall(
        r"^\s*[0-9a-f]{4}:[0-9a-f]{8}\s+(\S+)\s+([0-9a-f]{8})\s+", text, re.M | re.I)}
    locations = {va: mapped[symbols[va]] for va in sites}
    for va, location in locations.items():
        if va != 0x4b3b88:  # Application pointer in zero-initialized data.
            pe.read(location, 1, code=True)
    return locations


def capture(exe):
    import frida
    image = exe.read_bytes()
    config = json.loads((exe.parent / "capture.json").read_text())
    if hashlib.sha256(image).hexdigest() != config["sha256"]:
        raise ValueError("unexpected executable")
    options = dict(inputs=[list(data) for _, data, _ in packets()], args=ARGS, seed=SEED,
                   streamBytes=STREAM_BYTES, streamCases=STREAM_CASES, objectBytes=OBJECT_BYTES,
                   storageBytes=storage_case()[1], archiveOffset=gzip_stream.archive_offset(image),
                   writeLengths=gzip_stream.write_lengths(), packs=config["packs"], locations=config["locations"])
    done = threading.Event()
    events = []

    def observe(event, data):
        events.append(event)
        done.set()

    pid = frida.spawn([str(exe)], cwd=str(exe.parent))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda *_: done.set())
        agent = session.create_script(AGENT.replace("OPTIONS", json.dumps(options)) + gzip_stream.AGENT)
        agent.on("message", observe)
        agent.load()
        if not done.is_set():
            frida.resume(pid)
            done.wait(30)
        if not events or events[0]["type"] != "send":
            raise RuntimeError(events or "no VM call observed")
        print(json.dumps(events[0]["payload"]))
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def probe(work, image, packs, locations=None):
    import match_leaf as leaf
    runtime = Path(os.environ.get("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida"))
    env = dict(os.environ, WINEPREFIX=str(runtime / "wine"), LIBGL_ALWAYS_SOFTWARE="1")
    exe = work / "bulanci.exe"
    exe.write_bytes(image)
    (work / "sample.bin").write_bytes(gzip_stream.sample())
    config = dict(sha256=hashlib.sha256(image).hexdigest(), packs=packs, locations=locations)
    (work / "capture.json").write_text(json.dumps(config))
    command = ["flock", "-o", str(runtime / "trace.lock"), "xvfb-run", "-a", "-s",
               "-screen 0 1024x768x16", "wine", str(runtime / "python.exe"),
               leaf.winpath(Path(__file__)), "--capture", leaf.winpath(exe)]
    return json.loads(subprocess.check_output(command, env=env))


def main():
    if len(sys.argv) == 3 and sys.argv[1] == "--capture":
        capture(Path(sys.argv[2]))
        return
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", nargs="?", type=Path, const=ROOT / "build/native/bulanci.exe",
                        help="also check a linked executable with a matching .map file")
    args = parser.parse_args()
    sys.path.insert(0, str(ROOT / "scripts"))
    import match_leaf as leaf
    os.environ.setdefault("WINEDEBUG", "-all")
    cases = list(packets())
    reference = leaf.reference_image()
    paths = sorted((ROOT / "orig").glob("*.eap"))
    packs = [leaf.winpath(path) for path in paths]
    archive_checks = gzip_stream.expected(reference, paths)
    traces = {}
    with tempfile.TemporaryDirectory() as tmp:
        traces["reference PE"] = probe(Path(tmp), reference, packs)
        traces["VC8 fixture"] = fixture(Path(tmp), cases, packs)
    if args.native:
        image = args.native.read_bytes()
        locations = linked_addresses(image, args.native.with_suffix(".map"))
        with tempfile.TemporaryDirectory() as tmp:
            traces["linked game"] = probe(Path(tmp), image, packs, locations)
    checks = cases + list(stream_cases())
    checks.append(("object round trip", None, [len(OBJECT_BYTES), *OBJECT_BYTES]))
    checks.append(storage_case())
    checks.extend(archive_checks)
    for label, results in traces.items():
        for (name, _, expected), actual in zip(checks, results, strict=True):
            if len(expected) != len(actual):
                raise RuntimeError(f"{label} {name} length expected {len(expected)}, got {len(actual)}")
            for index, (want, value) in enumerate(zip(expected, actual)):
                if value != want:
                    raise RuntimeError(f"{label} {name}[{index}] expected {want}, got {value}")
    print(f"{len(cases)} programs and {len(checks) - len(cases)} stream tests agree in {', '.join(traces)}")


if __name__ == "__main__":
    main()
