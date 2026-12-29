// Observe the game and its presented RGB565 back buffer in an offline training match.
const at = va => Process.mainModule.base.add(va - 0x400000);
const clock = at(0x4b3bd8);
const bounds = p => [0, 4, 8, 12].map(i => p.add(i).readS32());
let playing = false, firstShot = false, equipped = false;
let mine, explosion, start, tick, growth, clear, terminal, activeDeath;
const pending = [];

function record(name, ...args) {
    if (start !== undefined)
        send({event: name, elapsed: tick - start, args});
}

// Keep inputs to the scheduler identical after the mine triggers. No view,
// animation, hit, score or release callback is replaced.
Interceptor.attach(at(0x42e790), {
    onLeave() {
        if (start !== undefined) {
            tick += stepMs;
            clock.writeU32(tick);
        }
    }
});
Interceptor.attach(at(0x424610), {
    onEnter() { if (!playing) send('menu'); }
});
Interceptor.attach(at(0x41ff90), {
    onEnter(args) { args[0].add(0xd4).writeU32(24591); },
    onLeave() { playing = true; send('arena'); }
});
Interceptor.attach(at(0x41fce0), {
    onEnter() { firstShot = true; }
});
const pickup = new NativeFunction(at(0x41eba0), 'void', ['pointer', 'uint8', 'uint8'],
                                  {abi: 'thiscall', traps: 'none'});
Interceptor.attach(at(0x4208c0), {
    onEnter() {
        const actor = this.context.ecx;
        if (playing && firstShot && !equipped && actor.add(0x70).readU8() === 0) {
            equipped = true;
            pickup(actor, 2, 255);
        }
    }
});
Interceptor.attach(at(0x41e070), {
    onEnter() {
        if (equipped && start === undefined) {
            mine = this.context.ecx;
            this.trigger = true;
        }
    },
    onLeave(result) {
        if (this.trigger && (result.toUInt32() & 255)) record('detonated');
    }
});
Interceptor.attach(at(0x41ce30), {
    onEnter(args) {
        if (!mine || explosion) return;
        start = tick = clock.readU32();
        explosion = this.context.ecx;
        record('create', bounds(args[0]), args[1].toUInt32() & 255);
    }
});
for (const [va, event] of [[0x4165b0, 'detach'], [0x419ca0, 'unregister'],
                           [0x4245c0, 'release'], [0x41c010, 'mineDestructor'],
                           [0x41ab50, 'deletingDestructor']]) {
    Interceptor.attach(at(va), {
        onEnter(args) {
            const object = va === 0x419ca0 ? args[0] : this.context.ecx;
            if (mine && mine.equals(object)) this.kind = 'mine';
            else if (explosion && explosion.equals(object)) this.kind = 'explosion';
            if (this.kind === 'mine' && event === 'detach' && start === undefined)
                start = tick = clock.readU32();
            if (this.kind) record(event, this.kind);
        },
        onLeave() {
            if (!this.kind || event !== 'release') return;
            record('released', this.kind);
            if (this.kind === 'mine') mine = null;
            else {
                explosion = null;
                pending.push('released');
                clear = tick + 350;
            }
        }
    });
}
Interceptor.attach(at(0x41efe0), {
    onEnter(args) {
        if (!explosion || !this.context.ecx.equals(explosion.add(0x8c))) return;
        const time = args[1].toUInt32() & 0xffff;
        record('animation', time);
        if (time === 0xffff) {
            terminal = true;
            pending.push('terminal');
        }
    }
});
// CDeath draws the feathers underneath the last blast image. Capture that
// layer before and after the real blit, including its current video frame.
Interceptor.attach(at(0x419130), {
    onEnter() {
        const view = this.context.ecx;
        if (terminal && view.readPointer().equals(at(0x482184))) {
            activeDeath = view;
            this.death = true;
        }
    },
    onLeave() { if (this.death) activeDeath = null; }
});
Interceptor.attach(at(0x4368d0), {
    onEnter(args) {
        if (!activeDeath) return;
        const image = this.context.ecx;
        if (image.add(4).readS32() !== 800 || image.add(8).readS32() !== 600) return;
        record('feathers', activeDeath.add(0xa8 + 0x38).readS32(), bounds(args[0]));
        this.pixels = image.add(28).readPointer();
        send('before', this.pixels.readByteArray(960000));
    },
    onLeave() { if (this.pixels) send('after', this.pixels.readByteArray(960000)); }
});
Interceptor.attach(at(0x41e140), {
    onEnter() {
        if (!explosion || !explosion.equals(this.context.ecx)) return;
        record('blast', bounds(explosion.add(0x20)));
        growth = tick + 140;
        pending.push('spark');
    }
});
Interceptor.attach(at(0x41b250), {
    onEnter(args) {
        if (explosion && explosion.equals(this.context.ecx))
            record('point', bounds(args[0]), args[2].toInt32(), args[3].toUInt32() & 255, args[4].toInt32());
    }
});
Interceptor.attach(at(0x417e80), {
    onEnter(args) { record('hit', ...[0, 1, 2].map(i => args[i].toUInt32() & 255)); }
});
Interceptor.attach(at(0x41f900), {
    onEnter() { this.actor = this.context.ecx; },
    onLeave() { record('death', this.actor.add(0x70).readU8(), this.actor.add(0x13c).readS32()); }
});
Interceptor.attach(at(0x412850), {
    onEnter(args) { record('score', args[0].toUInt32() & 255, args[1].toInt32()); }
});
Interceptor.attach(at(0x4276c0), {
    onEnter(args) { record('panel', args[0].toUInt32() & 255, args[1].toUInt32() & 255); }
});
Interceptor.attach(at(0x429930), {
    onEnter() {
        if (start === undefined || !this.returnAddress.equals(at(0x42bd0a))) return;
        terminal = false;
        if (tick >= growth) { pending.push('growth'); growth = undefined; }
        if (tick >= clear) { pending.push('cleared'); clear = undefined; }
        if (!pending.length) return;
        const image = this.context.ecx.add(4);
        if (image.add(4).readS32() !== 800 || image.add(8).readS32() !== 600 ||
            image.add(16).readS32() !== 1600) throw Error('Unexpected framebuffer geometry');
        for (const phase of pending.splice(0)) {
            record('present', phase);
            send(phase, image.add(28).readPointer().readByteArray(960000));
        }
    }
});
