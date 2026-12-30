"use strict";

if (Process.arch !== "ia32") throw Error("expected an x86 executable");
const at = key => Process.mainModule.base.add(config.sites[key] - 0x400000);
const deliver = new NativeFunction(Process.getModuleByName("user32.dll").getExportByName("SendMessageW"),
    "int", ["pointer", "uint", "uint", "uint"], "stdcall");
let tick = 0, frames = 0, body = 0, renders = 0, locks = 0, unlocks = 0;
let buffer = null, capture = null;
let finishMenu = window => deliver(window, 0x10, 0, 0);

// Control only the external clock observations made by the two engine clock
// readers and the local-time call used for the initial random seed.
Interceptor.attach(at("clockApi").readPointer(), {
    onEnter() {
        this.init = this.returnAddress.equals(at("init").add(6));
        this.update = this.returnAddress.equals(at("update").add(6));
    },
    onLeave(result) {
        if (this.init) tick = 0;
        if (this.update) tick += config.interval;
        if (this.init || this.update) result.replace(10000 + tick);
    }
});
Interceptor.attach(at("dateApi").readPointer(), {
    onEnter(args) {
        if (this.returnAddress.equals(at("date").add(15))) this.systemTime = args[0];
    },
    onLeave() {
        if (!this.systemTime) return;
        [2026, 1, 4, 15, 12, 0, 0, 0].forEach((value, i) => this.systemTime.add(2 * i).writeU16(value));
    }
});

for (const name of ["menuDtor", "destroy", "gameDtor", "appDtor"]) {
    Interceptor.attach(at(name), {
        onEnter() { send({event: name, frame: frames}); }
    });
}
Interceptor.attach(at("release"), {
    onEnter() {
        this.image = this.context.ecx;
        this.attached = !this.image.add(0x4c).readPointer().isNull();
    },
    onLeave() {
        if (!this.image.add(0x4c).readPointer().isNull()) throw Error("surface still attached");
        send({event: "release", frame: frames, attached: this.attached});
    }
});
Interceptor.attach(at("main"), {
    onEnter() { send({event: "started"}); },
    onLeave(result) {
        if (locks !== unlocks || buffer) throw Error("unbalanced surface lifetime");
        const globals = ["window", "root", "modal", "mouse", "blend", "timers", "timerCount", "resources"];
        const retained = globals.filter(key => at(key).readU32() !== 0);
        send({event: "finished", result: result.toInt32(), retained, released: !retained.length});
    }
});
// The menu waits for a one-shot DirectSound buffer. Let the mixer finish
// before advancing the next virtual frame. A race here can change how many
// gun-cursor frames complete after the game reseeds the random generator.
if (config.training) {
    Interceptor.attach(at("menuExit"), {
        onEnter() { this.menu = this.context.ecx; },
        onLeave() {
            const player = this.menu.add(0xc4).readPointer();
            if (player.isNull()) throw Error("missing menu exit sound");
            const buffer = player.add(0x14).readPointer();
            if (buffer.isNull()) return; // The software path uses the engine clock.
            if (player.add(0x1c).readU16()) throw Error("unexpected looping menu sound");
            const getStatus = new NativeFunction(buffer.readPointer().add(0x24).readPointer(),
                "int", ["pointer", "pointer"], "stdcall");
            const status = Memory.alloc(4);
            const started = Date.now();
            for (;;) {
                if (getStatus(buffer, status) < 0) throw Error("menu sound status unavailable");
                if (!(status.readU32() & 1)) break;
                if (Date.now() - started > 10000) throw Error("menu exit sound did not finish");
                Thread.sleep(0.01);
            }
        }
    });
}

function selectTraining(window, start, lobby) {
    function click(elapsed, x, y) {
        const point = (y << 16) | x;
        if (elapsed === 0) deliver(window, 0x200, 0, point);
        if (elapsed === 10) deliver(window, 0x201, 1, point);
        if (elapsed === 20) deliver(window, 0x202, 0, point);
    }
    if (!lobby) {
        click(body - start - 75, 287, 198);
        click(body - start - 142, 304, 529);
    } else {
        click(body - lobby - 80, 304, 529);
    }
}

const training = config.training ? trainingSession() : null;
if (config.clicks) {
    const actions = new Map(config.clicks);
    Interceptor.attach(at("connect"), {
        onEnter() {
            send({failure: "offline lobby replay unexpectedly reached DirectPlay"});
            recv("stop", () => {}).wait();
        }
    });
    Interceptor.attach(at("body"), {
        onLeave() {
            if (!actions.has(frames)) return;
            const message = actions.get(frames);
            actions.delete(frames);
            const [x, y] = config.positions[frames - 1];
            deliver(at("window").readPointer(), message, message === 0x201 ? 1 : 0, (y << 16) | x);
        }
    });
}
Interceptor.attach(at("body"), {
    onEnter() { body++; },
    onLeave() { if (training) training.advance(); }
});
Interceptor.attach(at("render"), {onEnter() { renders++; }});
Interceptor.attach(at("lock"), {
    onEnter() { this.surface = this.context.ecx; },
    onLeave(result) {
        if (!(result.toInt32() & 255)) return;
        if (buffer) throw Error("nested backbuffer lock");
        if (this.surface.add(32).readPointer().isNull()) throw Error("lock returned no pixels");
        buffer = this.surface;
        locks++;
    }
});

function rects(list) {
    const count = list.add(8).readU32();
    const entries = list.readPointer();
    return Array.from({length: count}, (_, i) =>
        [0, 4, 8, 12].map(offset => entries.add(i * 16 + offset).readS32()));
}

Interceptor.attach(at("unlock"), {
    onEnter() {
        if (!buffer || !buffer.equals(this.context.ecx)) throw Error("unlock of a different backbuffer");
        if (!this.returnAddress.equals(at("render").add(0x10a)) || frames >= config.frames) return;
        const app = buffer.sub(0x7c);
        const pending = rects(app.add(0x254)), dirty = rects(app.add(0x264));
        if (!pending.length && !dirty.length) return;
        if (training) {
            if (!training.ready()) return;
        } else {
            const menu = app.add(0x280).readPointer();
            if (menu.isNull() || !menu.readPointer().equals(at("menu"))) return;
        }
        if (!app.add(0xe4).readU8()) throw Error("enable Windowed as described in trace_leaf.sh");
        if ([800, 600, 4, 1600].some((v, i) => buffer.add(8 + i * 4).readS32() !== v))
            throw Error("unexpected backbuffer format");
        if (at("time").readU32() !== tick) throw Error("clock diverged");
        capture = {
            pixels: buffer.add(32).readPointer().readByteArray(960000),
            state: {frame: frames + 1, tick, body, renders, locks, x: app.add(0xcc).readS32(),
                    y: app.add(0xd0).readS32(), cursor: [app.add(0xf0).readS32(), app.add(0xf4).readS32()],
                    pending, dirty}
        };
    },
    onLeave(result) {
        if (!(result.toInt32() & 255)) throw Error("backbuffer unlock failed");
        if (!buffer.add(32).readPointer().isNull()) throw Error("stale pixel buffer on unlock");
        buffer = null;
        unlocks++;
    }
});
// At the call to HandleBlitResult the stack holds a genuine return address.
// Immediately after Blt the same slot instead contains the caller's saved EDI.
Interceptor.attach(at("blitResult"), {
    onEnter(args) {
        if (!capture || !this.returnAddress.equals(at("flush").add(0x80))) return;
        if (capture.state.renders !== renders) throw Error("capture outlived its render");
        if (args[0].toInt32() < 0 || buffer) throw Error("windowed Blt failed");
        frames++;
        capture.state.presented = rects(this.context.ecx.add(0x254));
        if (training) capture.state.gameplay = training.stats;
        send(capture.state, capture.pixels);
        recv("captured", () => {}).wait();
        capture = null;
        if (training) return;
        const window = at("window").readPointer();
        // Send from the window thread while both engines are at the same
        // frame boundary. Posting mouse moves lets Windows coalesce them.
        if (frames === config.frames) {
            finishMenu(window);
        } else {
            const [x, y] = config.positions[frames - 1];
            deliver(window, 0x200, 0, (y << 16) | x);
        }
    }
});
Interceptor.flush();
