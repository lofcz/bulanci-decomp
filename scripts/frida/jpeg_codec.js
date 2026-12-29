"use strict";

const replay = new NativeFunction(library.getExportByName("Replay"), "int",
    ["pointer", "pointer", "uint", "pointer", "pointer"], {traps: "none"});
const testEncoders = new NativeFunction(library.getExportByName("TestEncoders"), "int",
    ["pointer", "pointer", "uint", "pointer", "pointer", "uint", "pointer", "pointer"], {traps: "none"});
// Let the engine and VC8 adapter catch and release the expected CDSException*.
const testCallbacks = new NativeFunction(library.getExportByName("TestCallbacks"), "int",
    ["pointer", "uint", "pointer"], {traps: "none", exceptions: "propagate"});
const method = (site, result, ...types) =>
    new NativeFunction(site, result, ["pointer", ...types], {abi: "thiscall", traps: "none"});
const create = new NativeFunction(at(0x437290), "pointer", [], {traps: "none"});
const cast = method(at(0x42e9f0), "pointer", "uint");
const allocate = method(at(0x436f40), "void", "int", "int", "int", "int", "int");
const fill = new NativeFunction(Process.getModuleByName("msvcrt.dll").getExportByName("memset"),
    "pointer", ["pointer", "int", "uint"]);
const pending = new Map();
let complete = false;
const pages = [], guards = [];

function guarded(size) {
    const allocation = Memory.alloc(size + 64);
    fill(allocation, 0x7d, 32);
    fill(allocation.add(size + 32), 0x7d, 32);
    guards.push([allocation, size]);
    return allocation.add(32);
}

function abortWrite() {
    const length = 4096 + 772 * 193;
    const a = guarded(length), b = guarded(length);
    const abort = new NativeFunction(library.getExportByName("TestFullStream"), "int",
        ["int", "pointer", "uint"], {traps: "all", exceptions: "propagate"});
    const localDestroy = new NativeFunction(library.getExportByName("DllDestroy"), "pointer", []);
    const thread = Process.getCurrentThreadId();
    const scans = [];
    for (const [dll, destroy] of [[0, at(0x45d1a0)], [1, localDestroy()]]) {
        let cleaned = 0;
        const hook = Interceptor.attach(destroy, {
            onEnter(args) {
                if (this.threadId !== thread) return;
                this.contextPtr = args[0];
                if (args[0].add(4).readPointer().isNull()) throw Error("missing JPEG pool");
            },
            onLeave() {
                if (!this.contextPtr) return;
                // jpeg_destroy must release the pools and clear global_state
                // before the stream exception reaches the surrounding caller.
                if (!this.contextPtr.add(4).readPointer().isNull() || this.contextPtr.add(20).readS32())
                    throw Error("JPEG state retained after write failure");
                ++cleaned;
            }
        });
        Interceptor.flush();
        try {
            const scan = abort(dll, dll ? b : a, length);
            if (scan <= 0 || cleaned !== 1)
                throw Error("JPEG write abort " + dll + " at " + scan + ", cleanups " + cleaned);
            scans.push(scan);
        } finally { hook.detach(); }
    }
    const compare = new NativeFunction(Process.getModuleByName("msvcrt.dll").getExportByName("memcmp"),
        "int", ["pointer", "pointer", "uint"]);
    if (scans[0] !== scans[1] || compare(a, b, length))
        throw Error("JPEG partial stream or interrupted scanline differs");
    File.writeAllBytes("jpeg-write.bin", a.readByteArray(length));
    return scans[0];
}

// Capture the original source refills. Reading the stream a second time could
// change the resource loader's position or trigger more decompression.
Interceptor.attach(at(0x431670), {
    onEnter(args) {
        this.contextPointer = args[0];
    },
    onLeave() {
        const state = pending.get(this.threadId);
        if (!state) return;
        const source = this.contextPointer.add(0x18).readPointer();
        const count = source.add(4).readU32();
        if (count > 4096 || state.used + count > state.size) throw Error("invalid JPEG refill");
        Memory.copy(state.buffer.add(state.used), source.readPointer(), count);
        state.used += count;
        ++state.reads;
    }
});

Interceptor.attach(at(0x431b70), {
    onEnter(args) {
        if (complete) return;
        const size = args[1].toInt32();
        if (size <= 0 || size > 16 * 1024 * 1024) throw Error("invalid JPEG size " + size);
        pending.set(this.threadId, {size, buffer: guarded(size), used: 0, reads: 0, image: args[2]});
    },
    onLeave() {
        const state = pending.get(this.threadId);
        if (!state) return;
        pending.delete(this.threadId);
        const {buffer, used, image, reads} = state;
        const width = image.add(4).readS32(), height = image.add(8).readS32();
        if (width <= 0 || height <= 0 || width * height > 8000000 || !reads)
            throw Error("invalid image");
        const bytes = width * height * 3;
        const output = guarded(bytes);
        const result = replay(base, buffer, used, image, output);
        if (result !== reads) throw Error("JPEG decode status " + result + ", expected " + reads);
        complete = true;
        const capacity = bytes * 4 + 0x10000;
        const a = guarded(capacity), b = guarded(capacity);
        const results = guarded(6 * 4);
        const table = guarded(4 * 4);
        for (let i = 0; i < 4; ++i) {
            const page = cast(create(), 13);
            allocate(page, 800, 600, 4, 0, -1);
            if (page.add(16).readS32() !== 1600) throw Error("unexpected RGB565 pitch");
            fill(page.add(28).readPointer(), 0x31, 960000);
            table.add(4 * i).writePointer(page);
            pages.push(page);
        }
        // The DLL uses these game-owned surfaces for the actual PE blits.
        const limit = 8 * 1024 * 1024, data = guarded(limit);
        const capture = guarded(9 * 4);
        fill(capture, 0, 9 * 4);
        capture.writePointer(data);
        capture.add(4).writeU32(limit);
        capture.add(12).writePointer(table);
        capture.add(16).writeS32(pages.length);
        const count = testEncoders(base, buffer, used, a, b, capacity, results, capture);
        if (count !== 1 + 11 * 7 * 2 * 5)
            throw Error("JPEG encode status " + count + " after " + results.readU32() + " cases");
        const encodedBytes = results.add(4).readU32();
        const inputBuffers = results.add(8).readU32(), outputBuffers = results.add(12).readU32();
        const maxReads = results.add(16).readU32(), maxWrites = results.add(20).readU32();
        if (maxReads < 2 || maxWrites < 2) throw Error("no multi-buffer stream");
        const callbacks = testCallbacks(a, capacity, capture);
        if (callbacks !== 4) throw Error("JPEG callback status " + callbacks);
        const length = capture.add(8).readU32(), screens = capture.add(20).readU32() + 1;
        if (!length || length > limit || screens > pages.length) throw Error("invalid JPEG capture");
        File.writeAllBytes("jpeg.bin", data.readByteArray(length));
        const info = {width, height, reads, used, count, encodedBytes, inputBuffers, outputBuffers,
                      maxReads, maxWrites, errors: callbacks + 1, screens};
        const frame = output.readByteArray(bytes);
        // Run outside the decode hook so Frida observes nested destruction.
        setImmediate(() => {
            info.interruptedScan = abortWrite();
            for (const [pointer, size] of guards) {
                for (const offset of [0, size + 32])
                    if (new Uint8Array(pointer.add(offset).readByteArray(32)).some(b => b !== 0x7d))
                        throw Error("JPEG guard overwritten");
            }
            presentPages(pages.slice(0, screens), () => {
                for (const page of pages) method(page.readPointer().add(8).readPointer(), "void")(page);
                send(info, frame);
            });
        });
    }
});

Interceptor.flush();
