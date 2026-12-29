"use strict";

if (Process.arch !== "ia32") throw Error("expected the pinned 32-bit game");
const base = Process.mainModule.base;
const at = va => base.add(va - 0x400000);
const dll = Module.load(DLL_FILE);
const adapt = (name, result, args) =>
    new NativeFunction(dll.getExportByName(name), result, args, {traps: "none"});
const traceShot = adapt("TraceShot", "uint", ["pointer", "pointer", "int", "pointer"]);
const traceActor = adapt("TraceActor", "uint", ["pointer", "pointer", "pointer"]);
const traceMovement = adapt("TraceMovement", "uint", ["pointer", "pointer", "pointer"]);
const traceSlot = adapt("TraceSlot", "uint", ["pointer", "pointer", "uint", "int", "uint8", "pointer"]);
const union = adapt("UnionRectangles", "void", ["pointer", "pointer"]);
const renderShot = adapt("RenderShot", "void", ["pointer", "pointer", "pointer"]);
const visiblePixels = adapt("VisiblePixels", "uint", ["pointer", "pointer", "pointer", "uint"]);
const compare = new NativeFunction(Process.getModuleByName("msvcrt.dll").getExportByName("memcmp"),
    "int", ["pointer", "pointer", "uint"], {traps: "none"});
const results = {unions: 0, slots: 0, masks: 0, queried: 0, movement: 0, zones: 0, trackedZones: 0, pistol: 0,
                 shotgun: 0, rendered: 0, visiblePistol: 0, visibleShotgun: 0};
const traces = {};
const shots = {};
const words = Memory.alloc(256);
const read = (p, count) => Array.from({length: count}, (_, i) => p.add(i * 4).readU32());
const rect = p => read(p, 4);

function check(name, actual, candidate) {
    if (JSON.stringify(actual) !== JSON.stringify(candidate))
        throw Error(name + " differs, game [" + actual + "] candidate [" + candidate + "]");
    results[name]++;
}

// Compare the native read-only queries in the same live scene. Include empty
// slots, individual visible players, mixed masks, and all four directions.
const slotQuery = new NativeFunction(at(0x4192b0), "uint8", ["pointer", "uint8", "int"],
    {abi: "thiscall", traps: "none"});
const maskQuery = new NativeFunction(at(0x4194b0), "uint8", ["pointer", "uint", "int"],
    {abi: "thiscall", traps: "none"});

function checkSlots(actor) {
    for (let direction = 0; direction < 4; direction++) {
        for (const [name, query, targets] of [
            ["slots", slotQuery, [0, 1, 2, 3, 255]],
            ["masks", maskQuery, [0, 1, 2, 4, 8, 15, 14]]
        ]) {
            for (const target of targets) {
                const expected = query(actor, target, direction);
                const count = traceSlot(base, actor, target, direction, +(query === maskQuery), words);
                if (count > 1) results.queried++;
                check(name, expected, words.add((count - 1) * 4).readU32());
            }
        }
    }
}

function checkUnions() {
    const original = new NativeFunction(at(0x433200), "pointer", ["pointer", "pointer"],
        {abi: "thiscall", traps: "none"});
    const cases = [[0, 0, 0, 0], [1, 4, 1, 5], [2, 4, 8, 3], [0, 0, 60, 41],
                   [-12, 4, 36, 24], [7, 45, 28, 73]];
    const a = Memory.alloc(16), b = Memory.alloc(16), other = Memory.alloc(16);
    for (const first of cases) {
        for (const second of cases) {
            first.forEach((v, i) => a.add(i * 4).writeS32(v));
            second.forEach((v, i) => other.add(i * 4).writeS32(v));
            Memory.copy(b, a, 16);
            original(a, other);
            union(b, other);
            check("unions", rect(a), rect(b));
        }
    }
}

// Stop the candidate at AdaptDisplayRect on a detached copy. Compare with
// the original at that same boundary, before any nested scene update.
const moving = Memory.alloc(0x19c);
const viewMethods = Memory.alloc(0x80);
const movement = {};
const state = (actor, proposed) => [
    ...rect(proposed), actor.add(0xa4).readS32(), ...read(actor.add(0x10c), 4),
    actor.add(0x148).readS32(), ...read(actor.add(0x15c), 2)
];
const captureMove = new NativeCallback((actor, proposed) => {
    movement[Process.getCurrentThreadId()] = state(actor, proposed);
    return 1;
}, "uint8", ["pointer", "pointer"], "thiscall");
Interceptor.attach(at(0x41af70), {
    onEnter() {
        const actor = this.context.ecx;
        if (actor.add(0x70).readU8() >= 4 || actor.add(0x84).readPointer().isNull()) return;
        if (actor.add(0x70).readU8() === 0 && results.slots < 100) checkSlots(actor);
        Memory.copy(moving, actor, 0x19c);
        Memory.copy(viewMethods, actor.readPointer(), 0x80);
        viewMethods.add(0x20).writePointer(captureMove);
        moving.writePointer(viewMethods);
        if (traceMovement(base, moving, words) || !movement[this.threadId])
            throw Error("unexpected movement callbacks");
    }
});
Interceptor.attach(at(0x4175f0), {
    onEnter() {
        if (!this.returnAddress.equals(at(0x41b15a)) || !movement[this.threadId]) return;
        const actual = state(this.context.ecx, this.context.esp.add(4).readPointer());
        check("movement", actual, movement[this.threadId]);
        delete movement[this.threadId];
    }
});

// Capture only direct calls made by the observed method. The actor and weapon
// can also call these functions indirectly during a nested game update.
function observe(va, emit) {
    Interceptor.attach(at(va), {
        onEnter() {
            const self = this.context.ecx;
            if (va === 0x41edf0) delete shots[self.toString()];
            const record = traces[this.threadId];
            if (!record || this.returnAddress.compare(at(record.begin)) < 0 ||
                this.returnAddress.compare(at(record.end)) >= 0) return;
            const arg = i => this.context.esp.add(4 + i * 4).readPointer();
            emit(record.actual, arg, self, record);
        }
    });
}

observe(0x42c480, (out, arg) => out.push(1, ...rect(arg(0))));
observe(0x41f0c0, out => out.push(2));
observe(0x419fd0, (out, arg) => out.push(3, arg(0).readU32(), ...rect(arg(0).add(8))));
Interceptor.attach(at(0x4173f0), {
    onEnter() { this.fromPistol = this.returnAddress.equals(at(0x41fd0f)); },
    onLeave(result) {
        if (this.fromPistol) traces[this.threadId].actual.push(4, result.toUInt32() & 255);
    }
});
observe(0x4179a0, (out, arg) => out.push(5, arg(0).toUInt32()));
observe(0x439940, (out, arg) => out.push(6, arg(0).toUInt32() & 255));
observe(0x417500, out => out.push(7));
observe(0x41edf0, (out, arg, shot, record) => {
    out.push(8, ...read(arg(0), 2), arg(1).toUInt32(), arg(2).toUInt32() & 255,
             arg(3).toUInt32() & 255, arg(4).toUInt32() & 255, arg(5).toUInt32());
    shots[shot.toString()] = record.name;
});
observe(0x41a390, (out, arg) => out.push(9, arg(1).toUInt32() & 255));

for (const [begin, end, kind, name] of [[0x41fce0, 0x41fde4, 0, "pistol"],
                                        [0x41fdf0, 0x41fec9, 1, "shotgun"]]) {
    Interceptor.attach(at(begin), {
        onEnter() {
            this.previous = traces[this.threadId];
            const count = traceShot(base, this.context.ecx, kind, words);
            traces[this.threadId] = {begin, end, name, actual: [], candidate: read(words, count)};
        },
        onLeave() {
            const {actual, candidate} = traces[this.threadId];
            traces[this.threadId] = this.previous;
            check(name, actual, candidate);
        }
    });
}

// Use the original base view and collision results. Recompute the four zone
// rectangles on detached nodes so stale values cannot produce a passing test.
const clone = Memory.alloc(0x19c);
const zones = Memory.alloc(0x80);
Interceptor.attach(at(0x41fb90), {
    onEnter() {
        this.actor = this.context.ecx;
        this.bounds = this.context.esp.add(4).readPointer();
        this.previous = traces[this.threadId];
        traces[this.threadId] = {begin: 0x41fb90, end: 0x41fca0, actual: []};
    },
    onLeave() {
        const {actual} = traces[this.threadId];
        traces[this.threadId] = this.previous;
        Memory.copy(clone, this.actor, 0x19c);
        const tracked = !clone.add(0x178).readPointer().isNull();
        if (tracked) {
            for (let i = 0; i < 4; i++) {
                const ptr = clone.add(0x178 + i * 4);
                const node = zones.add(i * 0x20);
                Memory.copy(node, ptr.readPointer(), 0x20);
                for (let j = 0; j < 4; j++) node.add(8 + j * 4).writeS32(-12345);
                ptr.writePointer(node);
            }
        }
        const count = traceActor(clone, this.bounds, words);
        check("zones", actual, read(words, count));
        if (tracked) {
            for (let i = 0; i < 4; i++) {
                const original = this.actor.add(0x178 + i * 4).readPointer();
                if (compare(original.add(8), zones.add(i * 0x20 + 8), 16) !== 0)
                    throw Error("danger zone " + i + " bounds differ");
            }
            results.trackedZones++;
        }
    }
});

// Start both draws from the same locked 800x600 RGB565 back buffer. Compare
// every pixel and always leave the game with the result of its own draw.
const length = 800 * 600 * 2;
const before = Memory.alloc(length);
const after = Memory.alloc(length);
const buffers = {};
Interceptor.attach(at(0x417bd0), {
    onEnter() {
        this.shot = this.context.ecx;
        this.name = shots[this.shot.toString()];
        if (!this.name) return;
        this.app = at(0x4b3b88).readPointer();
        const surface = this.app.add(0x80);
        this.pixels = surface.add(28).readPointer();
        if (surface.add(16).readU32() * surface.add(8).readU32() !== length ||
            this.pixels.isNull()) throw Error("unsupported render target");
        Memory.copy(before, this.pixels, length);
    },
    onLeave() {
        if (!this.name) return;
        Memory.copy(after, this.pixels, length);
        Memory.copy(this.pixels, before, length);
        try {
            renderShot(base, this.app, this.shot);
            if (compare(this.pixels, after, length) !== 0) throw Error(this.name + " pixels differ");
            results.rendered++;
            if (!buffers[this.name])
                buffers[this.name] = {before: Memory.alloc(length), after: Memory.alloc(length)};
            const shot = buffers[this.name];
            if (!shot.pending && compare(before, after, length) !== 0) {
                Memory.copy(shot.before, before, length);
                Memory.copy(shot.after, after, length);
                shot.pending = true;
            }
        } finally {
            Memory.copy(this.pixels, after, length);
        }
    }
});

// RenderFrame unlocks at 42BD05, after all views and the gun cursor. Retain
// that final composed image only if projectile pixels are still visible.
Interceptor.attach(at(0x429930), {
    onEnter() {
        if (!this.returnAddress.equals(at(0x42bd0a))) return;
        const pixels = this.context.ecx.add(4 + 28).readPointer();
        for (const name in buffers) {
            const shot = buffers[name];
            if (!shot.pending) continue;
            shot.pending = false;
            if (!visiblePixels(shot.before, shot.after, pixels, length / 2)) continue;
            const key = name === "pistol" ? "visiblePistol" : "visibleShotgun";
            if (++results[key] === 1) send(name, pixels.readByteArray(length));
            if (Object.values(results).every(Boolean)) send("covered");
        }
    }
});

// Give the local training actor the shotgun via the actual pickup method,
// after the pistol has produced a visible shot. No inventory fields are set.
const pickup = new NativeFunction(at(0x41eba0), "void", ["pointer", "uint8", "uint8"],
    {abi: "thiscall", traps: "none"});
let equipped = false;
Interceptor.attach(at(0x4208c0), {
    onEnter() {
        const actor = this.context.ecx;
        if (actor.add(0x70).readU8() === 0 && results.visiblePistol && !equipped) {
            equipped = true;
            pickup(actor, 1, 255);
        }
    }
});
let ready = false;
Interceptor.attach(at(0x424610), {
    onEnter() {
        if (!ready) {
            ready = true;
            checkUnions();
            send("ready");
        }
    }
});
rpc.exports = {results() { return results; }};
