"use strict";

if (Process.arch !== "ia32") throw Error("expected the x86 game");
const base = Process.mainModule.base;
const library = Module.load(dllPath);
const replay = new NativeFunction(library.getExportByName("Replay"), "int",
    ["pointer", "pointer", "uint", "uint", "pointer", "uint", "pointer"], {traps: "none"});
const compareSwitches = new NativeFunction(library.getExportByName("CompareSwitches"), "int",
    ["pointer"], {traps: "none"});

// The first image resource arrives after stream and image class registration.
// Run on this game thread, with independent objects for both implementations.
const hook = Interceptor.attach(base.add(0x31b70), {
    onLeave() {
        hook.detach();
        const switchCalls = compareSwitches(base);
        if (switchCalls !== 8 + 16 + 1)
            throw Error("track switch observer count or ordering differs: " + switchCalls);
        const edge = File.readAllBytes("edge.bin");
        const sprite = Memory.alloc(edge.byteLength);
        sprite.writeByteArray(edge);
        const pitch = sprite.add(16).readU32() * 2;
        const sample = Memory.alloc(pitch * sprite.add(20).readU32());
        const edgeFrames = sprite.add(32).readU32() + 1;
        const edgeStats = Memory.alloc(7 * 4);
        const result = replay(base, sprite, edge.byteLength, edgeFrames, sample, pitch, edgeStats);
        const edgeDecoded = edgeStats.readU32();
        if (result !== 0 || edgeDecoded !== (edgeFrames + 2) * 3)
            throw Error("FLX boundary case status " + result + " at frame " + edgeStats.add(24).readU32());
        const bytes = File.readAllBytes("sprites.bin");
        const input = Memory.alloc(bytes.byteLength);
        input.writeByteArray(bytes);
        const width = input.readU32(), height = input.add(4).readU32();
        const resources = input.add(8).readU32(), frames = input.add(12).readU32();
        const length = width * height * 2;
        const output = Memory.alloc(length);
        const stats = Memory.alloc(7 * 4);
        let record = input.add(16);
        for (let i = 0; i < resources; ++i) {
            const id = record.readU32(), size = record.add(4).readU32();
            const count = record.add(8).readU32();
            const x = record.add(12).readU32(), y = record.add(16).readU32();
            const status = replay(base, record.add(20), size, count,
                output.add((y * width + x) * 2), 2 * width, stats);
            if (status !== 0)
                throw Error("FLX " + id + " status " + status + " at frame " + stats.add(24).readU32());
            record = record.add(20 + size);
        }
        const decoded = stats.readU32(), dirty = stats.add(4).readU32();
        const moves = stats.add(8).readU32(), regions = stats.add(12).readU32();
        const hints = stats.add(16).readU32(), seeks = stats.add(20).readU32();
        if (decoded !== (frames + 2 * resources) * 3 || !dirty || !moves || !regions || !hints || !seeks)
            throw Error("incomplete FLX replay");
        send({width, height, resources, frames, decoded, dirty, moves, regions, hints, seeks,
              switchCalls, edgeDecoded},
             output.readByteArray(length));
    }
});
Interceptor.flush();
