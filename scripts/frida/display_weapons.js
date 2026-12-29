// Extend the training replay at the pickup boundary. DirectInput, the
// animation scheduler and the arena still drive every shot and inventory swap.
const pickupWeapon = new NativeFunction(at("pickup"), "void", ["pointer", "uint8", "uint8"],
    {abi: "thiscall", traps: "none"});
const kindOf = actor => actor.add(0xf8).readPointer().add(0x64).readU8();
const ammoOf = (actor, kind) => actor.add(0x11c + kind).readU8();
const pointOf = actor => [actor.add(0x20).readS32(), actor.add(0x24).readS32()];
const tests = config.blast ? (config.remote ? [2, 3] : [2]) : [4, 5, 2];
let actor, next = 0, active, actions = [], drawn = [];
const entities = new Map();
let sequence = 0;

Interceptor.attach(at("primary"), {onEnter() {
    if (this.context.ecx.add(0x70).readU8() !== 0 || next === tests.length) return;
    actor = this.context.ecx;
    const kind = tests[next];
    if (kind === 3 && !armed) return;
    if (kindOf(actor) !== kind) {
        pickupWeapon(actor, kind, 255);
        if (kindOf(actor) !== kind) throw Error("weapon pickup failed");
        actions.push({op: "pickup", kind, ammo: ammoOf(actor, kind)});
    }
}});
Interceptor.attach(at("dispatchWeapon"), {onEnter() {
    const weapon = this.context.ecx;
    if (!actor || !weapon.add(0x54).readPointer().equals(actor)) return;
    const kind = weapon.add(0x64).readU8();
    actions.push({op: "fire", kind, ammo: ammoOf(actor, kind)});
}});
Interceptor.attach(at("decrement"), {
    onEnter() {
        if (!actor || !this.context.ecx.equals(actor)) return;
        this.kind = kindOf(actor);
        this.before = ammoOf(actor, this.kind);
    },
    onLeave() {
        if (this.kind === undefined) return;
        actions.push({op: "ammo", kind: this.kind, before: this.before,
                      after: ammoOf(actor, this.kind)});
    }
});
Interceptor.attach(at("frameTime"), {
    onEnter(args) {
        // The secondary ODSImage vptr is four bytes into CWeapon.
        const receiver = this.context.ecx;
        if (!actor || !receiver.add(0x50).readPointer().equals(actor)) return;
        const kind = receiver.add(0x60).readU8();
        if (!tests.includes(kind)) return;
        this.previous = active;
        this.frame = active = {op: "notify", kind, time: args[1].toUInt32() & 65535,
            facing: actor.add(0xd4).readU8(), position: pointOf(actor), ammo: ammoOf(actor, kind)};
        actions.push(active);
    },
    onLeave() {
        if (!this.frame) return;
        const {kind, time} = this.frame;
        if (time === 65535 && kind === tests[next] && ammoOf(actor, kind) === 0) ++next;
        active = this.previous;
    }
});
Interceptor.attach(at("playSound"), {onEnter(args) {
    if (active) active.sound = args[0].toInt32();
}});
Interceptor.attach(at("post"), {onEnter(args) {
    if (!active || (args[1].toUInt32() & 65535) !== 0xd9) return;
    if (!this.context.ecx.equals(actor.add(0x10)) || args[0].toUInt32() !== 0x200)
        throw Error("depletion event routed to the wrong owner");
    actions.push({op: "post", kind: args[2].toUInt32()});
}});
Interceptor.attach(at("actorEvent"), {
    onEnter(args) {
        if (!actor || (args[0].toUInt32() & 65535) !== 0xd9 ||
            !this.context.ecx.equals(actor)) return;
        this.depleted = args[1].toUInt32();
    },
    onLeave() {
        if (this.depleted !== undefined)
            actions.push({op: "handled", kind: this.depleted, equipped: kindOf(actor)});
    }
});
for (const name of ["shot", "mine"]) {
    Interceptor.attach(at(name), {
        onEnter(args) {
            const id = this.context.ecx.toString();
            entities.delete(id);
            if (!active) return;
            this.entity = this.context.ecx;
            this.details = {id: ++sequence, kind: active.kind};
            if (name === "shot") {
                if ((args[3].toUInt32() & 255) !== 0 || !args[5].isNull())
                    throw Error("unexpected projectile owner or sprite");
                this.details.origin = [args[0].readS32(), args[0].add(4).readS32()];
                this.details.facing = args[2].toUInt32() & 255;
                this.details.type = args[4].toUInt32() & 255;
            } else if (!actor.equals(args[0])) {
                throw Error("mine has the wrong owner");
            }
        },
        onLeave() {
            if (!this.entity) return;
            this.details.position = pointOf(this.entity);
            // CShot can resolve a collision at the muzzle and hide itself
            // before the arena receives the object.
            if (name === "shot") this.details.expired = !!this.entity.add(0xa8).readU8();
            active.created = this.details;
            entities.set(this.entity.toString(), this.details);
        }
    });
}
Interceptor.attach(at("addEntity"), {onEnter(args) {
    if (active && active.created && entities.get(args[0].toString()) === active.created)
        active.added = args[1].toUInt32() & 255;
}});
Interceptor.attach(at("destroyMine"), {onEnter() { entities.delete(this.context.ecx.toString()); }});

let mine, explosion, death, armed, events = [];
if (config.blast) {
    const bounds = p => [0, 4, 8, 12].map(i => p.add(i).readS32());
    const record = (op, ...args) => events.push({op, args});
    Interceptor.attach(at("mine"), {onEnter(args) {
        if (actor && actor.equals(args[0])) mine = this.context.ecx;
    }});
    Interceptor.attach(at("arm"), {onEnter() {
        if (mine && this.context.ecx.equals(mine.add(0xf0))) {
            armed = true;
            record("arm", pointOf(actor));
        }
    }});
    Interceptor.attach(at("detonate"), {
        onEnter() { this.local = mine && this.context.ecx.equals(mine); },
        onLeave(result) {
            if (this.local && (result.toUInt32() & 255)) record("detonate", pointOf(actor));
        }
    });
    Interceptor.attach(at("blast"), {onEnter(args) {
        if (!mine || !args[0].equals(mine.add(0x20))) return;
        explosion = this.context.ecx;
        record("blast", bounds(args[0]), args[1].toUInt32() & 255);
    }});
    Interceptor.attach(at("blastTime"), {onEnter(args) {
        if (explosion && this.context.ecx.equals(explosion.add(0x8c)))
            record("time", args[1].toUInt32() & 65535);
    }});
    Interceptor.attach(at("areaDamage"), {onEnter() {
        if (explosion && this.context.ecx.equals(explosion))
            record("damage", bounds(explosion.add(0x20)));
    }});
    Interceptor.attach(at("hit"), {onEnter(args) {
        if (explosion) record("hit", ...[0, 1, 2].map(i => args[i].toUInt32() & 255));
    }});
    Interceptor.attach(at("death"), {onEnter(args) {
        if (!actor || !actor.equals(args[0])) return;
        death = this.context.ecx;
        record("death", pointOf(actor), args[2].toUInt32());
    }});
    for (const op of ["detach", "unregister", "freeView"]) {
        Interceptor.attach(at(op), {
            onEnter(args) {
                const object = op === "unregister" ? args[0] : this.context.ecx;
                if (mine && object.equals(mine)) this.kind = "mine";
                if (explosion && object.equals(explosion)) this.kind = "blast";
                if (death && object.equals(death)) this.kind = "death";
                if (this.kind) record(op, this.kind);
            },
            onLeave() {
                if (!this.kind || op !== "freeView") return;
                record("released", this.kind);
                if (this.kind === "mine") mine = null;
                if (this.kind === "blast") explosion = null;
                if (this.kind === "death") death = null;
            }
        });
    }
}

// Keep only changed pixels that survive later views and the gun cursor. The
// display harness verifies this composed image against the actual X desktop.
for (const name of config.blast ? ["bitmap", "player"] : ["bullet", "bitmap"]) {
    Interceptor.attach(at(name), {
        onEnter() {
            if (!buffer) return;
            const view = this.context.ecx;
            let entity = entities.get(view.toString());
            if (config.blast) {
                if (explosion && view.equals(explosion)) entity = {kind: "blast"};
                if (death && view.equals(death)) entity = {kind: "death"};
                if (explosion && view.equals(actor)) entity = {kind: "actor"};
                if (!entity) return;
            } else if (!entity || (name === "bitmap") !== (entity.kind === 2)) return;
            const rect = view.add(0x30);
            const x = Math.max(0, rect.readS32()), y = Math.max(0, rect.add(4).readS32());
            const right = Math.min(800, rect.add(8).readS32());
            const bottom = Math.min(600, rect.add(12).readS32());
            if (right <= x || bottom <= y) return;
            const pixels = buffer.add(32).readPointer().add(y * 1600);
            const size = (bottom - y) * 1600;
            this.draw = {entity, pixels, x, y, right, bottom, size,
                         before: new Uint16Array(pixels.readByteArray(size))};
        },
        onLeave() {
            if (!this.draw) return;
            const {entity, pixels, x, y, right, bottom, size, before} = this.draw;
            const after = new Uint16Array(pixels.readByteArray(size));
            const changed = [];
            for (let row = y; row < bottom; ++row) {
                for (let col = x; col < right; ++col) {
                    const i = (row - y) * 800 + col;
                    if (before[i] !== after[i]) changed.push([row * 800 + col, after[i], before[i]]);
                }
            }
            if (changed.length) drawn.push({id: entity.id, kind: entity.kind, x, y, changed});
        }
    });
}
Interceptor.attach(at("unlock"), {onEnter() {
    // A render without either list skips Blt. Keep its events until the next
    // displayed frame, including detach callbacks between animation ticks.
    if (!capture || !(capture.state.pending.length || capture.state.dirty.length)) return;
    const final = new Uint16Array(capture.pixels);
    const visible = [], under = new Map(), sample = [];
    for (const {id, kind, x, y, changed} of drawn) {
        const count = changed.filter(([i, pixel]) => final[i] === pixel).length;
        if (count) visible.push({id, kind, x, y, count});
        if (kind === "death" || kind === "actor")
            for (const [i, pixel, before] of changed) under.set(i, [pixel, before]);
        if (kind === "blast" && events.some(event => event.op === "damage")) {
            for (const [i, pixel, before] of changed) {
                if (final[i] !== pixel) continue;
                const layer = under.get(i);
                sample.push([i, before, layer && layer[0] === before ? layer[1] : null]);
            }
        }
    }
    capture.state.weapons = {actions, visible};
    if (config.blast) {
        capture.state.blast = {events, sample};
        events = [];
    }
    actions = [];
    drawn = [];
}});
Interceptor.flush();
