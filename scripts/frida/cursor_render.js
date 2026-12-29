"use strict";

// The launcher checks the game hash before attaching. Only operate on the
// current game's locked 16-bit back buffer and the cursor it actually draws.
const config = OPTIONS;
if (Process.arch !== "ia32") throw Error("expected the x86 game");
const base = Process.mainModule.base;
const at = va => base.add(va - 0x400000);
const render = new NativeFunction(Module.load(config.dll).getExportByName("RenderCursor"),
    "uint", ["pointer", "pointer", "pointer", "uint", "int", "pointer"], {traps: "none"});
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

function replay(stage, erase) {
    const count = render(base, current.app, current.mouse, current.tick, erase, nativeRects);
    const expected = current[stage];
    requireEqual(count === expected.length && count <= 4, stage + " dirty count");
    for (let i = 0; i < count; ++i) {
        const actual = rect(nativeRects.add(i * 16));
        requireEqual(actual.every((value, j) => value === expected[i][j]), stage + " dirty rect " + i);
    }
    check(stage);
    retain(stage);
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
            for (const stage of ["before", "draw", "eraseInput", "erase"]) {
                buffers[stage] = {};
                parts.forEach(([name, p, n]) => { buffers[stage][name] = Memory.alloc(n); });
            }
        }
        requireEqual(buffers.bytes === bytes, "display changed");
        current = {app, mouse, pixels, bytes, parts, width, height, draw: [], erase: [],
                   tick: at(0x4b3bd8).readU32(), thread: this.threadId};
        capture("before");
        collecting = current.draw;
        this.tracked = true;
    },
    onLeave() {
        if (!this.tracked) return;
        collecting = null;
        capture("draw");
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
