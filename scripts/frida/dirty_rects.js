"use strict";

// Operate only in the disposable x86 game started by dirty_rects.py.
if (Process.arch !== "ia32") throw Error("expected the x86 game");
const at = va => Process.mainModule.base.add(va - 0x400000);
const dll = Module.load(dllPath);
const P = "pointer";
const call = (address, args, abi = "thiscall") =>
    new NativeFunction(address, "void", args, {abi, traps: "none"});
call(dll.getExportByName("Bind"), [P, P, P], "mscdecl")(at(0x4b7c94), at(0x42f730), at(0x434c20));
const merge = call(dll.getExportByName("Coalesce"), [P, P, P]);
const original = call(at(0x42b5a0), [P, P, P]);
const resize = call(dll.getExportByName("Resize"), [P, "int"]);
const move = call(dll.getExportByName("Move"), [P, P, "int"], "mscdecl");
const moveOriginal = call(at(0x42a130), [P, P, "int"], "mscdecl");
const compare = new NativeFunction(Process.getModuleByName("msvcrt.dll").getExportByName("memcmp"),
    "int", [P, P, "uint"], {traps: "none"});
const stats = {frame: 0, moves: 0, synthetic: 0, pending: 0, dirty: 0, changed: 0};

function makeList(growth) {
    const list = Memory.alloc(16);
    list.add(12).writeU32(growth);
    return list;
}

function cloneList(list) {
    const copy = makeList(list.add(12).readU32());
    const capacity = list.add(4).readU32();
    if (capacity) {
        resize(copy, capacity);
        Memory.copy(copy.readPointer(), list.readPointer(), capacity * 16);
    }
    copy.add(8).writeU32(list.add(8).readU32());
    return copy;
}

function checkList(expected, actual, label) {
    if (compare(expected.add(4), actual.add(4), 12) !== 0)
        throw Error(label + " capacity, count or growth");
    const bytes = 16 * expected.add(4).readU32();
    if (bytes && compare(expected.readPointer(), actual.readPointer(), bytes) !== 0)
        throw Error(label + " rectangle data");
}

function exercise(app) {
    const a = Memory.alloc(256), b = Memory.alloc(256);
    for (let dst = 0; dst < 6; dst++) {
        for (let src = 0; src < 6; src++) {
            for (const n of [0, 1, 3, 10]) {
                for (let i = 0; i < 64; i++) a.add(4 * i).writeU32(17 * i + 1);
                Memory.copy(b, a, 256);
                moveOriginal(a.add(dst * 16), a.add(src * 16), n);
                move(b.add(dst * 16), b.add(src * 16), n);
                if (compare(a, b, 256) !== 0) throw Error("move " + [dst, src, n]);
                stats.moves++;
            }
        }
    }
    const rect = Memory.alloc(16);
    function sequence(rects) {
        const expected = makeList(8), actual = makeList(8);
        for (const area of rects) {
            area.forEach((v, i) => rect.add(i * 4).writeS32(v));
            original(app, expected, rect);
            merge(app, actual, rect);
            checkList(expected, actual, "case " + stats.synthetic + " " + area);
            stats.synthetic++;
        }
        resize(expected, 0);
        resize(actual, 0);
    }
    sequence([[-8, -8, 0, 3], [4, 4, 4, 8], [0, 0, 10, 10], [0, 0, 10, 10],
              [2, 2, 9, 8], [-8, -8, 25, 30], [798, 598, 812, 620], [0, 0, 800, 600]]);
    sequence([[2, 0, 24, 28], [48, 0, 68, 28], [21, 2, 55, 24], [5, 0, 72, 30]]);
    // Straddle the absolute 5000-pixel and relative 40 percent merge limits.
    for (const [w, h, x, y] of [[51, 51, 50, 50], [52, 51, 51, 50],
                              [156, 140, 144, 100], [157, 140, 144, 100]])
        sequence([[0, 0, w, h], [x, y, x + w, y + h]]);
    let seed = 0x328ea9;
    const rand = limit => ((seed = (1664525 * seed + 1013904223) >>> 0) >>> 8) % limit;
    for (let i = 0; i < 24; ++i) {
        sequence(Array.from({length: 80}, () => {
            const x = rand(1000) - 100, y = rand(800) - 100;
            return [x, y, x + rand(200) - 8, y + rand(150) - 8];
        }));
    }
}

// Drive both lists from the same pre-call state. The live game consumes the
// rebuilt result. Its own code runs on an independent copy including unused
// capacity and any slots made vacant by a previous recursive merge.
function install(app) {
    Interceptor.attach(at(0x42b5a0), {
        onEnter() {
            if (!this.context.ecx.equals(app)) return;
            const stack = this.context.esp;
            const list = stack.add(4).readPointer();
            // The original may re-enter with one of our cloned lists.
            if (!list.equals(app.add(0x254)) && !list.equals(app.add(0x264))) return;
            this.live = list;
            this.area = Memory.alloc(16);
            Memory.copy(this.area, stack.add(8).readPointer(), 16);
            this.copy = cloneList(this.live);
            merge(app, this.live, this.area);
            stack.add(4).writePointer(this.copy);
            stack.add(8).writePointer(this.area);
        },
        onLeave() {
            if (!this.live) return;
            const which = this.live.equals(app.add(0x254)) ? "pending" : "dirty";
            checkList(this.copy, this.live, which + " at frame " + stats.frame);
            resize(this.copy, 0);
            stats[which]++;
        }
    });
    Interceptor.flush();
}

let app, locked = false;
const bytes = 960000, rendered = Memory.alloc(bytes), previous = Memory.alloc(bytes);
Interceptor.attach(at(0x429930), {
    onEnter() {
        if (stats.frame === frames || !this.returnAddress.equals(at(0x42bd0a))) return;
        const buffer = this.context.ecx, owner = buffer.sub(0x7c);
        const menu = owner.add(0x280).readPointer();
        if (menu.isNull() || !menu.readPointer().equals(at(0x4836b4))) return;
        if (!owner.add(0xe4).readU8()) throw Error("enable Windowed as described in trace_leaf.sh");
        if (buffer.add(8).readS32() !== 800 || buffer.add(12).readS32() !== 600 ||
            buffer.add(16).readS32() !== 4 || buffer.add(20).readS32() !== 1600)
            throw Error("expected the 800x600 RGB565 backbuffer");
        if (!app) {
            app = owner;
            exercise(app);
            install(app);
            return;
        }
        Memory.copy(rendered, buffer.add(32).readPointer(), bytes);
        locked = true;
    }
});

// Observe HandleBlitResult at entry so the saved registers inside FlushDirtyRects stay intact.
Interceptor.attach(at(0x42a550), {
    onEnter(args) {
        if (!locked || !this.context.ecx.equals(app) || !this.returnAddress.equals(at(0x42bb60))) return;
        locked = false;
        if (args[0].toInt32() < 0) throw Error("DirectDraw presentation failed");
        if (stats.frame && compare(rendered, previous, bytes) !== 0) stats.changed++;
        Memory.copy(previous, rendered, bytes);
        stats.frame++;
        stats.x = app.add(0xcc).readS32();
        stats.y = app.add(0xd0).readS32();
        if (stats.frame === frames && (!stats.changed || !stats.dirty || !stats.pending))
            throw Error("insufficient live redraw coverage");
        send(stats, rendered.readByteArray(bytes));
        recv("captured", () => {}).wait();
    }
});
Interceptor.flush();
