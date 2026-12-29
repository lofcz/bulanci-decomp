"use strict";

const config = OPTIONS;
if (Process.arch !== "ia32") throw Error("expected the x86 game");
const base = Process.mainModule.base;
const library = Module.load(config.dll);
const render = new NativeFunction(library.getExportByName("RenderText"),
    "int", ["pointer", "pointer", "pointer", "pointer", "pointer", "pointer", "int"],
    {traps: "none"});
const blit = new NativeFunction(library.getExportByName("Blit"),
    "void", ["pointer", "pointer", "pointer", "pointer", "pointer", "pointer", "int"],
    {traps: "none"});
const checkPixels = new NativeFunction(library.getExportByName("CheckPixels"),
    "int", ["pointer", "pointer", "pointer", "pointer", "pointer", "int"], {traps: "none"});
const compare = new NativeFunction(Process.getModuleByName("msvcrt.dll").getExportByName("memcmp"),
    "int", ["pointer", "pointer", "uint"], {traps: "none"});

function check(ok, message) {
    if (!ok) throw Error(message);
}

function clone(address, bytes) {
    const result = Memory.alloc(bytes);
    Memory.copy(result, address, bytes);
    return result;
}

function rect(address) {
    return [0, 4, 8, 12].map(offset => address.add(offset).readS32());
}

function describe(surface) {
    if (surface.isNull()) return {bytes: 0};
    const width = surface.add(4).readS32();
    const height = surface.add(8).readS32();
    const format = surface.add(12).readS32();
    const stride = surface.add(16).readS32();
    const colors = surface.add(52).readS32();
    const palette = (colors > 0 && colors <= 256) ? colors * 4 : 0;
    const bytes = stride * height + palette;
    const pixels = surface.add(28).readPointer();
    check(width > 0 && height > 0 && stride > 0 && format >= 0 && format <= 6 &&
          bytes <= 16 * 1024 * 1024 && !pixels.isNull(), "unexpected display");
    return {width, height, format, stride, palette, bytes};
}

// Each replay owns its pixels. The game retains its locked DirectDraw
// buffer, live text, source font, palette and clip for the whole call.
function copySurface(surface, bytes) {
    if (surface.isNull()) return {surface, pixels: NULL};
    const copy = clone(surface, 0x48);
    const pixels = clone(surface.add(28).readPointer(), bytes);
    copy.add(28).writePointer(pixels);
    return {surface: copy, pixels};
}

let count = 0;
let tested = false;
let retained = false;

function run(name, state, sample, expected, isProbe) {
    const {font, style, text, dimensions, original} = state;
    check(render(base, font, text, sample.bounds, sample.surface, style, 0) >= 0,
          name + " renderer raised an exception");
    const bounds = rect(sample.bounds);
    check(compare(sample.bounds, expected.bounds, 16) === 0, name + " bounds differ");
    let changed = false;
    let clip = null;
    if (dimensions.bytes) {
        clip = rect(sample.surface.add(36));
        check(compare(sample.surface.add(36), expected.surface.add(36), 16) === 0, name + " clip differs");
        check(compare(sample.pixels, expected.pixels, dimensions.bytes) === 0, name + " pixels differ");
        changed = compare(sample.pixels, original.pixels, dimensions.bytes) !== 0;
        if (config.capture && changed &&
                ((!isProbe && !retained) || name === "align-5" || name === "live-" + config.count)) {
            for (const [stage, image] of [["before", original], ["game", expected], ["vc8", sample]]) {
                send({name: name + "-" + stage}, image.pixels.readByteArray(dimensions.bytes));
            }
            if (!isProbe) retained = true;
        }
    }
    send({name, bounds, clip, changed, flags: style.readU32(), ...dimensions});
}

// Exercise the 7 x 7 supported format pairs, including entries without an
// optimized pixel kernel. Each buffer contains guards outside the image.
function rasterCases(surface) {
    const width = 24, height = 12, guard = 32;
    const bits = [1, 2, 4, 8, 16, 24, 32];
    function seed(length, salt) {
        const values = new Uint8Array(length);
        for (let i = 0; i < length; ++i)
            values[i] = (i * 181 + (i >> 4) * 29 + salt) & 255;
        const bytes = Memory.alloc(length);
        bytes.writeByteArray(values.buffer);
        return bytes;
    }
    function box(left, top, right, bottom) {
        const bounds = Memory.alloc(16);
        [left, top, right, bottom].forEach((value, i) => bounds.add(4 * i).writeS32(value));
        return bounds;
    }
    function image(format, salt, extra = 0, bottomUp = false) {
        const copy = clone(surface, 0x48);
        const stride = Math.ceil(width * bits[format] / 32) * 4 + extra;
        const entries = 2 ** Math.min(bits[format], 24);
        const palette = entries <= 256 ? entries * 4 : 0;
        const size = guard + palette + stride * height + guard;
        const pixels = seed(size, salt);
        copy.add(4).writeS32(width);
        copy.add(8).writeS32(height);
        copy.add(12).writeS32(format);
        copy.add(16).writeS32(bottomUp ? -stride : stride);
        copy.add(20).writeS32(-1);
        copy.add(24).writeU8(255);
        copy.add(28).writePointer(pixels.add(guard + (bottomUp ? (height - 1) * stride : 0)));
        copy.add(32).writePointer(NULL);
        Memory.copy(copy.add(36), box(1, 1, width - 1, height - 1), 16);
        copy.add(52).writeS32(entries);
        return {copy, size, pixels, begin: guard + palette, end: size - guard};
    }
    const dest = box(5, 2, 18, 10);
    const area = box(1, 1, 14, 9);
    const empty = box(2, 1, 2, 9);
    const mismatch = box(1, 1, 15, 9);
    const clipped = box(-3, -2, 10, 6);
    const mask = seed(width * height, 91);
    const palette = seed(256 * 4, 17);
    const options = Memory.alloc(20);
    options.add(4).writeU32(0x8090a0);
    options.add(8).writeU32(0);
    options.add(12).writePointer(mask);
    options.add(16).writePointer(palette);
    const modes = [
        {to: NULL, from: NULL}, {to: clipped}, {flags: 1}, {flags: 4},
        {flags: 0x20}, {flags: 0x24}, {flags: 0x10}, {flags: 8},
        {key: 1}, {alpha: 123}, {plane: mask}, {alpha: 204, plane: mask},
        {alpha: 0, skip: true}, {from: empty, skip: true}, {to: empty, skip: true},
        {from: mismatch, skip: true}
    ];
    let pairs = 0, changed = 0, stores = 0;
    for (let src = 0; src < bits.length; ++src) {
        for (const [extra, bottomUp] of [[0, false], [3, false], [1, true]]) {
            const game = image(src, 47, extra, bottomUp);
            const test = image(src, 47, extra, bottomUp);
            const count = checkPixels(base, game.copy, test.copy, game.pixels, test.pixels, game.size);
            check(count === width * height * 3,
                  "pixel format " + src + " stride " + game.copy.add(16).readS32() + " status " + count);
            stores += count;
        }
        const input = image(src, 139);
        for (let dst = 0; dst < bits.length; ++dst) {
            const game = image(dst, 23);
            const test = image(dst, 23);
            const before = clone(game.pixels, game.size);
            for (const {flags = 0, to = dest, from = area, key = -1, alpha = 255,
                        plane = NULL, skip = false} of modes) {
                input.copy.add(20).writeS32(key);
                input.copy.add(24).writeU8(alpha);
                input.copy.add(32).writePointer(plane);
                options.writeU32(flags);
                Memory.copy(game.pixels, before, game.size);
                Memory.copy(test.pixels, before, test.size);
                blit(base, game.copy, to, input.copy, from, flags ? options : NULL, 1);
                blit(base, test.copy, to, input.copy, from, flags ? options : NULL, 0);
                const context = "blit " + src + " to " + dst + " case " + (pairs % modes.length);
                check(compare(game.pixels, test.pixels, game.size) === 0, context + " pixels differ");
                check(compare(game.pixels, before, game.begin) === 0 &&
                      compare(game.pixels.add(game.end), before.add(game.end), guard) === 0,
                      context + " destination guard or palette changed");
                const wrote = compare(game.pixels, before, game.size) !== 0;
                check(wrote !== skip, context + " unexpected write status");
                if (wrote) ++changed;
                ++pairs;
            }
        }
    }
    send({pairs, changed, stores});
}

function probes(state) {
    const {font, original, dimensions} = state;
    const {width, height, bytes} = dimensions;
    const ref = copySurface(original.surface, bytes);
    const test = copySurface(original.surface, bytes);
    const style = clone(state.style, 20);
    const bounds = Memory.alloc(16);
    const full = [0, 0, width, height];
    function probe(name, flags, text, area, measure = false) {
        const string = text === null ? NULL : Memory.allocUtf16String(text);
        style.writeU32(flags);
        style.add(4).writeS32(1);
        style.add(8).writeS32(2);
        area.forEach((value, i) => bounds.add(4 * i).writeS32(value));
        const expected = measure ? {surface: NULL, pixels: NULL} : ref;
        const sample = measure ? {surface: NULL, pixels: NULL} : test;
        for (const image of [expected, sample]) {
            image.bounds = clone(bounds, 16);
            if (!measure) {
                Memory.copy(image.pixels, original.pixels, bytes);
                Memory.copy(image.surface.add(36), original.surface.add(36), 16);
            }
        }
        check(render(base, font, string, expected.bounds, expected.surface, style, 1) >= 0,
            name + " reference raised an exception");
        run(name, {font, style, text: string, dimensions: measure ? {bytes: 0} : dimensions, original},
            sample, expected, true);
    }
    for (const y of [0, 4, 8]) {
        for (const x of [0, 1, 2]) {
            const flags = x | y;
            probe("align-" + flags, flags, "A\tW\n\x01az\n\x02M", full);
        }
    }
    probe("monospace", 0x20, "Wi.Wi", full);
    probe("clip", 0, "Wide", [-3, -2, Math.min(20, width), Math.min(11, height)]);
    probe("fit", 0x15, "A B\nW", full);
    probe("measure", 0x1a, "M\t.\nB", full, true);
    probe("long", 0x10, "abcdef".repeat(90), full, true);
    probe("empty", 0x10, "", full, true);
    probe("null", 0x10, null, full, true);
    style.add(16).writeU32(0x909090);
    probe("color", 0, "Žlutý", full);
    rasterCases(original.surface);
    tested = true;
}

Interceptor.attach(base.add(0x4375e0 - 0x400000), {
    onEnter() {
        if (count >= config.count) return;
        const stack = this.context.esp;
        const font = this.context.ecx;
        const text = stack.add(4).readPointer();
        const bounds = stack.add(8).readPointer();
        const surface = stack.add(12).readPointer();
        const style = stack.add(16).readPointer();
        const dimensions = describe(surface);
        const original = copySurface(surface, dimensions.bytes);
        const sample = copySurface(surface, dimensions.bytes);
        sample.bounds = clone(bounds, 16);
        this.call = {font, text, style: clone(style, 20), dimensions, original, sample, bounds, surface};
    },
    onLeave() {
        if (!this.call) return;
        const {surface, bounds, sample, dimensions} = this.call;
        const pixels = surface.isNull() ? NULL : surface.add(28).readPointer();
        run("live-" + (++count), this.call, sample, {surface, pixels, bounds}, false);
        if (!tested && dimensions.bytes) probes(this.call);
        if (count === config.count) send({done: true});
    }
});
Interceptor.flush();
