// Loaded by display_loop.py alongside display_loop.js for offline training.
function trainingSession() {
    let start, lobby, world, firstPoll, closed;
    const stats = {
        polls: 0, queries: 0, pressed: 0, held: 0, released: 0, dispatched: 0,
        player: 0, action: 0, primary: 0, bullet: 0, bounds: []
    };
    let previous = -1, current = -1, pending;
    for (const stage of ["start", "lobby", "world"]) {
        Interceptor.attach(at(stage), {
            onEnter(args) {
                if (stage === "start") start = body;
                if (stage === "lobby") lobby = body;
                const state = {event: stage, tick, body, renders, locks};
                if (stage === "world") {
                    world = body;
                    // The game derives its own level seed when the local session opens.
                    state.seed = args[0].add(0xd4).readU32();
                }
                send(state);
            }
        });
    }
    Interceptor.attach(at("connect"), {
        onEnter() {
            send({failure: "training selection unexpectedly reached DirectPlay"});
            recv("stop", () => {}).wait();
        }
    });

    // Apply the same scan-code sequence at the DirectInput boundary. The
    // original keyboard object still polls, compares edges, and uses the
    // configured bindings. The sequence uses arrows and Space.
    const keys = config.scanCodes || [0xcd, 0x39, 0x39, 0xcb, 0x39, 0x39, 0xc8, 0x39, 0xd0, 0x39];
    Interceptor.attach(at("keyboard"), {
        onEnter() { this.keyboard = this.context.ecx; },
        onLeave() {
            const device = this.keyboard.add(0x208).readPointer();
            const getState = device.readPointer().add(0x24).readPointer();
            Interceptor.attach(getState, {
                onEnter(args) {
                    if (args[0].equals(device) && args[1].toInt32() === 256 &&
                            this.returnAddress.equals(at("poll").add(0x2a)))
                        this.scanCodes = args[2];
                },
                onLeave(result) {
                    if (!this.scanCodes || result.toInt32() < 0) return;
                    if (!firstPoll) {
                        firstPoll = body;
                        send({event: "playing", tick, body, renders, locks});
                    }
                    stats.polls++;
                    const elapsed = body - firstPoll;
                    const scan = keys[Math.floor(elapsed / 31) % keys.length];
                    previous = current;
                    current = elapsed % 31 < 15 ? scan : -1;
                    if (current !== -1) this.scanCodes.add(current).writeU8(0x80);
                }
            });
            Interceptor.flush();
        }
    });

    // The local player checks six bindings in action order. Holding a key
    // must not dispatch another action until the sample changes.
    Interceptor.attach(at("edge"), {
        onEnter(args) {
            if (pending) throw Error("missing player action after keyboard edge");
            const key = args[0].toInt32() & 255;
            const wasDown = key === previous, down = key === current;
            this.expected = down === wasDown ? 0 : down ? 1 : 2;
            this.action = stats.queries++ % 6;
            if (wasDown && down) stats.held++;
        },
        onLeave(result) {
            if (result.toInt32() !== this.expected) throw Error("incorrect keyboard edge");
            if (!this.expected) return;
            const pressed = this.expected === 1;
            stats[pressed ? "pressed" : "released"]++;
            pending = {action: this.action, pressed};
        }
    });
    Interceptor.attach(at("dispatch"), {
        onEnter(args) {
            if (!pending || (args[0].toInt32() & 255) !== 0 ||
                (args[1].toInt32() & 255) !== pending.action ||
                !!(args[2].toInt32() & 255) !== pending.pressed)
                throw Error("player action does not match the sampled key");
            stats.dispatched++;
            pending = null;
        }
    });

    for (const operation of ["action", "primary", "bullet"]) {
        Interceptor.attach(at(operation), {
            onEnter() { stats[operation]++; }
        });
    }
    if (config.actor) observeMovement(stats);
    Interceptor.attach(at("player"), {
        onEnter() {
            const actor = this.context.ecx;
            if (actor.add(0x70).readU8() !== 0) return;
            stats.player++;
            stats.bounds = [0x20, 0x24, 0x28, 0x2c].map(offset => actor.add(offset).readS32());
        }
    });

    function click(window, elapsed, x, y) {
        const point = (y << 16) | x;
        if (elapsed === 0) deliver(window, 0x200, 0, point);
        if (elapsed === 10) deliver(window, 0x201, 1, point);
        if (elapsed === 20) deliver(window, 0x202, 0, point);
    }

    function advance() {
        if (!start) return;
        const window = at("window").readPointer();
        if (!lobby) {
            click(window, body - start - 75, 287, 198); // one-player training
            click(window, body - start - 142, 304, 529); // Next
        } else if (!world) {
            click(window, body - lobby - 80, 304, 529); // Start
        }
        if (frames === config.frames && !closed) {
            closed = true;
            deliver(window, 0x10, 0, 0);
        }
    }

    return {stats, advance, ready: () => firstPoll && stats.player};
}

// Linked actor replay. Track the local player's collision correction through
// the actual view update, then follow each sprite to the displayed desktop.
function observeMovement(stats) {
    const coord = (p, off) => p.add(off).readS32();
    const read = (p, off, count) => Array.from({length: count}, (_, i) => coord(p, off + i * 4));
    const local = actor => !actor.add(0x70).readU8() && !actor.add(0x84).readPointer().isNull();
    let active, drawing;
    stats.steps = 0;
    Interceptor.attach(at("step"), {
        onEnter() {
            const actor = this.context.ecx;
            if (!local(actor)) return;
            this.actor = actor;
            this.outer = active;
            active = {delta: read(actor, 0x15c, 2), facing: coord(actor, 0xd4)};
        },
        onLeave(result) {
            if (!this.actor) return;
            if (!(result.toInt32() & 255) || !active.hitbox ||
                    read(this.actor, 0x15c, 2).some(Boolean))
                throw Error("incomplete movement step");
            active.bounds = read(this.actor, 0x20, 4);
            active.offsets = read(this.actor, 0x10c, 4);
            stats.steps++;
            stats.step = active;
            active = this.outer;
        }
    });
    Interceptor.attach(at("clamp"), {
        onEnter(args) {
            if (!active || !local(this.context.ecx)) return;
            this.hitbox = args[2];
            active.proposed = read(this.hitbox, 0, 4);
            const parent = this.context.ecx.add(0x4c).readPointer();
            if (!parent.isNull()) {
                const [l, t, r, b] = read(parent, 0x20, 4);
                active.arena = [0, 0, r - l, b - t];
            }
        },
        onLeave() {
            if (this.hitbox) active.hitbox = read(this.hitbox, 0, 4);
        }
    });
    Interceptor.attach(at("player"), {
        onEnter() {
            const actor = this.context.ecx;
            if (!local(actor)) return;
            const weapon = actor.add(0xf8).readPointer();
            drawing = {body: actor.add(0xf0).readPointer(), weapon: weapon.add(0x50).readPointer()};
            stats.pose = {frame: frames + 1, facing: coord(actor, 0xd4), steps: stats.steps,
                          screen: read(actor, 0x30, 2), offsets: read(actor, 0x10c, 4), samples: []};
        },
        onLeave() { drawing = null; }
    });
    Interceptor.attach(at("blit"), {
        onEnter(args) {
            if (!drawing) return;
            const part = args[1].equals(drawing.body) ? "body" : "weapon";
            if (!args[1].equals(drawing[part])) throw Error("unexpected player image");
            const [x, y, right, bottom] = read(args[0], 0, 4);
            const [sx, sy] = args[2].isNull() ? [0, 0] : read(args[2], 0, 2);
            const pose = stats.pose, index = part === "body" ? 0 : 2;
            if (x - sx !== pose.screen[0] + pose.offsets[index] ||
                y - sy !== pose.screen[1] + pose.offsets[index + 1])
                throw Error(part + " blit displaced from player offset");
            const top = Math.max(0, y), height = Math.min(600, bottom) - top;
            if (height <= 0) return;
            const pixels = this.context.ecx.add(28).readPointer().add(top * 1600);
            this.rows = () => new Uint16Array(pixels.readByteArray(1600 * height));
            this.before = this.rows();
            this.area = [part, Math.max(x, 0), Math.min(right, 800), top];
        },
        onLeave() {
            if (!this.before) return;
            const [part, left, right, top] = this.area, after = this.rows();
            for (let row = 0; row < after.length; row += 800) {
                for (let x = left; x < right; x++) {
                    if (this.before[row + x] === after[row + x]) continue;
                    stats.pose.samples.push([part, x, top + row / 800, after[row + x]]);
                    return;
                }
            }
        }
    });
}
