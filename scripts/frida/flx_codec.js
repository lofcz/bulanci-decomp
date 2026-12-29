"use strict";

const replay = new NativeFunction(library.getExportByName("Replay"), "int",
    ["pointer", "pointer", "uint", "uint", "pointer", "uint", "pointer"], {traps: "all"});
const compareSwitches = new NativeFunction(library.getExportByName("CompareSwitches"), "int",
    ["pointer"], {traps: "none"});

function showSheet(pages, source, width, height) {
    const method = (site, result, ...types) =>
        new NativeFunction(site, result, ["pointer", ...types], {abi: "thiscall", traps: "none"});
    const create = new NativeFunction(at(0x437290), "pointer", [], {traps: "none"});
    const cast = method(at(0x42e9f0), "pointer", "uint");
    const allocate = method(at(0x436f40), "void", "int", "int", "int", "int", "int");
    const fill = new NativeFunction(Process.getModuleByName("msvcrt.dll").getExportByName("memset"),
        "pointer", ["pointer", "int", "uint"]);
    for (let top = 0; top < height; top += 600) {
        for (let left = 0; left < width; left += 800) {
            const page = cast(create(), 13);
            allocate(page, 800, 600, 4, 0, -1);
            const pixels = page.add(28).readPointer();
            fill(pixels, 0x31, 960000);
            for (let y = 0; y < Math.min(600, height - top); ++y)
                Memory.copy(pixels.add(y * 1600), source.add(((top + y) * width + left) * 2),
                            Math.min(width - left, 800) * 2);
            pages.push(page);
        }
    }
}

// The first image resource arrives after stream and image class registration.
// Start outside the hook so Frida can observe each game decoder invocation.
const hook = Interceptor.attach(at(0x431b70), {
    onLeave() {
        hook.detach();
        setImmediate(exercise);
    }
});
Interceptor.flush();

function exercise() {
    const replayThread = Process.getCurrentThreadId();
    const calls = [0, 0, 0];
    const watch = [0x432740, 0x432780, 0x432800].map((va, i) =>
        Interceptor.attach(at(va), {onEnter() { if (this.threadId === replayThread) ++calls[i]; }}));
    Interceptor.flush();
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
    const edgeCalls = calls.slice();
    calls.fill(0);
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
    for (const listener of watch) listener.detach();
    const pages = [];
    showSheet(pages, output, width, height);
    showSheet(pages, sample, pitch / 2, sprite.add(20).readU32());
    File.writeAllBytes("edge.raw", sample.readByteArray(pitch * sprite.add(20).readU32()));
    presentPages(pages, () => {
        for (const page of pages)
            new NativeFunction(page.readPointer().add(8).readPointer(), "void", ["pointer"],
                {abi: "thiscall", traps: "none"})(page);
        send({width, height, resources, frames, decoded, dirty, moves, regions, hints, seeks,
              switchCalls, edgeDecoded, edgeCalls, calls}, output.readByteArray(length));
    });
}
