"use strict";

if (Process.arch !== "ia32") throw Error("expected the x86 game");
const base = Process.mainModule.base;
const library = Module.load(dllPath);
const replay = new NativeFunction(library.getExportByName("Replay"), "int",
    ["pointer", "pointer", "uint", "pointer", "pointer"], {traps: "none"});
const testEncoders = new NativeFunction(library.getExportByName("TestEncoders"), "int",
    ["pointer", "pointer", "uint", "pointer", "pointer", "uint", "pointer"], {traps: "none"});
const pending = new Map();
let complete = false;

// Capture the original source refills. Reading the stream a second time could
// change the resource loader's position or trigger more decompression.
Interceptor.attach(base.add(0x31670), {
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

Interceptor.attach(base.add(0x31b70), {
    onEnter(args) {
        if (complete) return;
        const size = args[1].toInt32();
        if (size <= 0 || size > 16 * 1024 * 1024) throw Error("invalid JPEG size " + size);
        pending.set(this.threadId, {size, buffer: Memory.alloc(size), used: 0, reads: 0, image: args[2]});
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
        const output = Memory.alloc(bytes);
        const result = replay(base, buffer, used, image, output);
        if (result !== reads) throw Error("JPEG decode status " + result + ", expected " + reads);
        complete = true;
        const capacity = bytes * 4 + 0x10000;
        const a = Memory.alloc(capacity), b = Memory.alloc(capacity);
        const results = Memory.alloc(6 * 4);
        const count = testEncoders(base, buffer, used, a, b, capacity, results);
        if (count !== 1 + 11 * 7 * 2 * 5)
            throw Error("JPEG encode status " + count + " after " + results.readU32() + " cases");
        const encodedBytes = results.add(4).readU32();
        const inputBuffers = results.add(8).readU32(), outputBuffers = results.add(12).readU32();
        const maxReads = results.add(16).readU32(), maxWrites = results.add(20).readU32();
        if (maxReads < 2 || maxWrites < 2) throw Error("no multi-buffer stream");
        send({width, height, reads, used, count, encodedBytes, inputBuffers, outputBuffers,
              maxReads, maxWrites}, output.readByteArray(bytes));
    }
});
Interceptor.flush();
