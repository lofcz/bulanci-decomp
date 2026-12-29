"use strict";

// The launcher checks the game hash before attaching. Only operate on the
// current game's locked 16-bit back buffer, cursor and temporary scrollbars.
const config = OPTIONS;
if (Process.arch !== "ia32") throw Error("expected the x86 game");
const base = Process.mainModule.base;
const at = va => base.add(va - 0x400000);
const adapter = Module.load(config.dll);
const method = (name, type, args) =>
    new NativeFunction(adapter.getExportByName(name), type, args, {traps: "none"});
const render = method("RenderCursor", "uint", ["pointer", "pointer", "pointer", "uint", "int", "pointer", "int"]);
const checkAllocations = method("CheckAllocations", "int", []);
const openCursor = method("OpenImageCursor", "pointer", []);
const closeCursor = method("CloseImageCursor", "void", ["pointer"]);
const imageCursor = method("RenderImageCursor", "uint", ["pointer", "int", "int", "pointer"]);
const openBar = method("OpenBar", "pointer", ["int"]);
const setBar = method("SetBar", "int", ["pointer", "int", "int", "int", "int", "int"]);
const renderBar = method("RenderBar", "void", ["pointer", "int"]);
const closeBar = method("CloseBar", "void", ["pointer"]);
const compare = new NativeFunction(Process.getModuleByName("msvcrt.dll").getExportByName("memcmp"),
    "int", ["pointer", "pointer", "uint"], {traps: "none"});
const nativeRects = Memory.alloc(4 * 16);
let frame = 0;
let current;
let collecting;
let buffers;

function requireEqual(ok, reason) {
    if (!ok) throw Error("cursor frame " + frame + " " + reason);
}

function pair(p) {
    return [p.readS32(), p.add(4).readS32()];
}

function rect(p) {
    return [...pair(p), ...pair(p.add(8))];
}

function writePair(p, x, y) {
    p.writeS32(x);
    p.add(4).writeS32(y);
}

function capture(stage) {
    current.parts.forEach(([name, p, n]) => Memory.copy(buffers[stage][name], p, n));
}

function restore(stage) {
    current.parts.forEach(([name, p, n]) => Memory.copy(p, buffers[stage][name], n));
}

function check(stage) {
    current.parts.forEach(([name, p, n]) => {
        requireEqual(compare(p, buffers[stage][name], n) === 0, stage + " mismatch in " + name);
    });
}

function retain(stage) {
    if (config.capture && [2, 35, 45].includes(frame))
        send({frame, stage}, current.pixels.readByteArray(current.bytes));
}

function checkDirty(stage, count) {
    const expected = current[stage];
    requireEqual(count === expected.length && count <= 4, stage + " dirty count");
    for (let i = 0; i < count; ++i) {
        const actual = rect(nativeRects.add(i * 16));
        requireEqual(actual.every((value, j) => value === expected[i][j]), stage + " dirty rect " + i);
    }
}

function replay(stage, erase) {
    const count = render(base, current.app, current.mouse, current.tick, erase, nativeRects, 0);
    checkDirty(stage, count);
    check(stage);
    retain(stage);
}

// Exercise the widget in isolation after the live cursor has been erased.
// The game retains keyboard focus while the detached widget handles the pointer.
function testBars() {
    const first = 1, thumb = 3, last = 5;
    const cases = [
        // Name, range, value, target, press, focus/disable flags.
        ["zero", 0, 0, 0, 0, 0, 0],
        ["disabled", 0, 100, 50, 0, 0, 4],
        ["first-hover", 0, 100, 0, first, 0, 0],
        ["first-press", 0, 100, 1, first, 1, 2],
        ["thumb-hover", -50, 50, 0, thumb, 0, 0],
        ["thumb-press", -1000000000, 1000000000, 500000000, thumb, 1, 2],
        ["last-hover", 0, 100, 99, last, 0, 0],
        ["last-press", 0, 100, 99, last, 1, 2]
    ];
    const complete = [];
    for (const horizontal of [0, 1]) {
        const bar = openBar(horizontal);
        const flags = bar.add(0x44);
        const states = bar.add(0xa4);
        const original = flags.readU16();
        try {
            const opacity = Array.from({length: 9}, (_, i) =>
                bar.add(0x80 + i * 4).readPointer().add(0x18));
            for (const [label, low, high, value, part, press, mask] of cases) {
                const name = (horizontal ? "horizontal-" : "vertical-") + label;
                flags.writeU16((flags.readU16() & ~6) | mask);
                const step = part === first ? -1 : part === last ? 1 : 0;
                requireEqual(setBar(bar, low, high, value, part, press) === value + step * press,
                    name + " value");
                const state = part ? (press ? 2 : 1) << (part - 1) : 0;
                requireEqual((states.readU8() & 63) === state, name + " pointer state");
                const initial = opacity.map(p => p.readU8());
                Memory.copy(current.pixels, buffers.erase.pixels, current.bytes);
                renderBar(bar, 0);
                requireEqual(compare(current.pixels, buffers.erase.pixels, current.bytes) !== 0,
                    name + " invisible");
                const expected = opacity.map(p => p.readU8());
                Memory.copy(buffers.draw.pixels, current.pixels, current.bytes);
                Memory.copy(current.pixels, buffers.erase.pixels, current.bytes);
                opacity.forEach((p, i) => p.writeU8(initial[i]));
                renderBar(bar, 1);
                requireEqual(compare(current.pixels, buffers.draw.pixels, current.bytes) === 0,
                    name + " pixels");
                requireEqual(opacity.every((p, i) => p.readU8() === expected[i]), name + " opacity");
                retain(name);
                complete.push(name);
            }
        } finally {
            flags.writeU16(original);
            closeBar(bar);
        }
    }
    return complete;
}

// Two independently allocated cursors save their own backgrounds. Borrow
// the active gun cursor's images only while testing these detached cursors.
function testImageCursor() {
    const position = current.app.add(0xf0);
    const previous = pair(position);
    const crosshair = current.mouse.add(0x200).readPointer();
    const dot = current.mouse.add(0x1fc).readPointer();
    const [width, height] = pair(crosshair.add(4));
    requireEqual(compare(crosshair.add(4), dot.add(4), 8) !== 0, "need different cursor sizes");
    const cases = [
        ["first", crosshair, 350, 260, 0, 0],
        ["offset", crosshair, 285, 290, 3, 5],
        ["upper-left", crosshair, 0, 0, 7, 9],
        ["lower-right", crosshair, current.width - 1, current.height - 1, width >> 1, height >> 1],
        ["resize", dot, 255, 180, 0, 0]
    ];
    const reference = openCursor(), native = openCursor();
    const complete = [];
    try {
        for (const [label, image, x, y, dx, dy] of cases) {
            writePair(position, x, y);
            for (const mouse of [reference, native]) {
                mouse.add(0xc).writePointer(image);
                writePair(mouse.add(0x10), dx, dy);
            }
            for (const erase of [0, 1]) {
                const stage = "image-" + label + (erase ? "-erase" : "-draw");
                Memory.copy(buffers.draw.pixels, current.pixels, current.bytes);
                imageCursor(reference, 0, erase, nativeRects);
                Memory.copy(buffers.eraseInput.pixels, current.pixels, current.bytes);
                Memory.copy(current.pixels, buffers.draw.pixels, current.bytes);
                const count = imageCursor(native, 1, erase, nativeRects);
                requireEqual(compare(native.add(0x78), reference.add(0x78), 16) === 0,
                    stage + " area");
                requireEqual(count === 1 && compare(nativeRects, reference.add(0x78), 16) === 0,
                    stage + " dirty rect");
                requireEqual(compare(current.pixels, buffers.eraseInput.pixels, current.bytes) === 0,
                    stage + " pixels");
                requireEqual((compare(current.pixels, buffers.erase.pixels, current.bytes) === 0) === !!erase,
                    stage + " visibility");
                if (!erase) retain(stage);
            }
            complete.push(label);
        }
    } finally {
        writePair(position, ...previous);
        for (const mouse of [reference, native]) {
            mouse.add(0xc).writePointer(NULL);
            closeCursor(mouse);
        }
    }
    return complete;
}

Interceptor.attach(at(0x42b8a0), {
    onEnter() {
        if (collecting && this.threadId === current.thread)
            collecting.push(rect(this.context.esp.add(4).readPointer()));
    }
});

Interceptor.attach(at(0x424610), {
    onEnter() {
        if (frame >= config.count) return;
        ++frame;
        const mouse = this.context.ecx;
        const app = at(0x4b3b88).readPointer();
        const surface = app.add(0x80);
        const [width, height] = pair(surface.add(4));
        const stride = surface.add(16).readS32();
        const pixels = surface.add(28).readPointer();
        const bytes = stride * height;
        requireEqual(surface.add(12).readS32() === 4 && stride === width * 2 &&
            bytes > 0 && bytes <= 16 * 1024 * 1024 && !pixels.isNull(), "unexpected display");
        const queue = mouse.add(0x208);
        const capacity = queue.add(4).readS32();
        requireEqual(capacity === 30 && !queue.readPointer().isNull(), "unexpected queue");
        // Snapshot only mutable input state. Vtables, active player, subscribed
        // images and allocations remain owned by the live engine.
        const parts = [
            ["pixels", pixels, bytes],
            ["cursor points", mouse.add(0x190), 32],
            ["sample tick", mouse.add(0x1f8), 4],
            ["flags", mouse.add(0x204), 3],
            ["size and head", queue.add(8), 8],
            ["queue entries", queue.readPointer(), capacity * 8]
        ];
        if (!buffers) {
            buffers = {bytes};
            for (const stage of ["before", "trial", "draw", "eraseInput", "erase"]) {
                buffers[stage] = {};
                parts.forEach(([name, p, n]) => { buffers[stage][name] = Memory.alloc(n); });
            }
        }
        requireEqual(buffers.bytes === bytes, "display changed");
        current = {app, mouse, pixels, bytes, parts, width, height, draw: [], erase: [],
                   tick: at(0x4b3bd8).readU32(), thread: this.threadId};
        capture("before");
        // The row, column and crosshair allocate immediately. The delayed
        // sprite first allocates when the next sample fills the queue.
        if (frame === 1 || (!mouse.add(0x206).readU8() && queue.add(8).readS32() === capacity - 1)) {
            try {
                current.trial = render(base, app, mouse, current.tick, 0, nativeRects, 1);
                capture("trial");
            } finally {
                restore("before");
            }
        }
        collecting = current.draw;
        this.tracked = true;
    },
    onLeave() {
        if (!this.tracked) return;
        collecting = null;
        capture("draw");
        if (current.trial !== undefined) {
            check("trial");
            checkDirty("draw", current.trial);
            current.allocations = checkAllocations();
            requireEqual(current.allocations >= 0, "saved image allocation mismatch");
        }
        requireEqual(compare(current.pixels, buffers.before.pixels, current.bytes) !== 0,
            "draw did not change the surface");
        try {
            restore("before");
            retain("before");
            replay("draw", 0);
        } finally {
            restore("draw");
        }
    }
});

Interceptor.attach(at(0x4249b0), {
    onEnter() {
        if (!current) return;
        requireEqual(this.context.ecx.equals(current.mouse) && this.threadId === current.thread,
            "cursor changed during presentation");
        // The player can publish new movement between presentation and
        // erasure. Both implementations must consume the updated offset.
        capture("eraseInput");
        collecting = current.erase;
        this.tracked = true;
    },
    onLeave() {
        if (!this.tracked) return;
        collecting = null;
        capture("erase");
        requireEqual(compare(current.pixels, buffers.before.pixels, current.bytes) === 0,
            "reference erase left pixels on the surface");
        // The DLL saved its own background during draw. Both erasures have
        // to reproduce the original pixels using these same saved images.
        try {
            restore("eraseInput");
            replay("erase", 1);
            const mouse = current.mouse;
            send({frame, width: current.width, height: current.height,
                allocations: current.allocations || 0,
                bars: frame === 2 ? testBars() : [],
                sprites: frame === 35 ? testImageCursor() : [],
                cursor: pair(mouse.add(0x190)), target: pair(mouse.add(0x198)),
                ready: mouse.add(0x206).readU8(), tick: current.tick,
                moved: buffers.eraseInput.flags.readU8(),
                lastTick: mouse.add(0x1f8).readU32(), queue: pair(mouse.add(0x210)),
                draw: current.draw, erase: current.erase});
        } finally {
            restore("erase");
            current = null;
        }
    }
});
Interceptor.flush();
