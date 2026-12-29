// Only in the disposable training game. Drive the local actor through the
// normal pair creation path. Observe both endpoints before the arena draws.
const at = va => Process.mainModule.base.add(hooks ? hooks[va] : va - 0x400000);
const rect = p => [0, 4, 8, 12].map(i => p.add(i).readS32());
const bounds = p => rect(p.add(0x20));
const face = new NativeFunction(at(0x4197b0), 'uint8', ['pointer', 'int', 'uint8'], 'thiscall');
const move = new NativeFunction(at(0x42cc80), 'void', ['pointer', 'int', 'int'], 'thiscall');
const travel = new NativeFunction(at(0x41db00), 'uint8',
    ['pointer', 'int', 'int', 'uint8'], 'thiscall');
let ready = false, actor = null, pending = false, capture = null;
const endpoints = {};

// Give the two training games the same random starting positions. Restrict
// the seed to the one srand call in CGaming's constructor.
Interceptor.attach(at(0x4477df), {
    onEnter(args) {
        if (this.returnAddress.equals(at(0x420114))) args[0] = ptr(1);
    }
});

Interceptor.attach(at(0x424610), {
    onEnter() {
        if (!ready) send({menu: true});
        ready = true;
    }
});

// Defer the display hooks until the training panel is being constructed.
Interceptor.attach(at(0x4280f0), {onEnter: install});

function install() {
    // Loading times vary under Wine. Wait until the local actor is visible.
    const render = Interceptor.attach(at(0x417640), {
        onEnter() {
            if (this.context.ecx.add(0x70).readU8() === 0) {
                render.detach();
                send({arena: true});
            }
        }
    });
    Interceptor.attach(at(0x4208c0), {
        onEnter() {
            const p = this.context.ecx;
            if (actor || p.add(0x70).readU8() !== 0) return;
            actor = p;
            face(p, 0, 0);
            move(p, 476, 373);
            send({start: bounds(p)});
            if (!travel(p, 375, 240, 1)) throw Error('TeleportTo rejected');
        }
    });
    Interceptor.attach(at(0x419130), {
        onEnter() {
            const p = this.context.ecx;
            if (!actor || !p.readPointer().equals(at(0x48245c)) ||
                !p.add(0xf0).readPointer().equals(actor)) return;
            const key = p.toString();
            if (!(key in endpoints)) {
                const source = p.add(0xf4).readU8() !== 0;
                endpoints[key] = source;
                send({source, bounds: bounds(p), collision: rect(p.add(0x74)),
                      active: p.add(0x69).readU8(), depth: p.add(0x6c).readS32()});
            }
            pending = true;
        }
    });
    Interceptor.attach(at(0x41fed0), {
        onEnter(args) {
            // OnFrameMarker receives the ODSImage subobject.
            this.key = this.context.ecx.sub(0x8c).toString();
            this.time = args[1].toInt32() & 0xffff;
        },
        onLeave() {
            if (this.key in endpoints)
                send({source: endpoints[this.key], time: this.time, player: bounds(actor)});
        }
    });
    // Read RGB565 before unlock, and only publish after a successful blit.
    Interceptor.attach(at(0x429930), {
        onEnter() {
            if (!pending || capture || !this.returnAddress.equals(at(0x42bd0a))) return;
            const b = this.context.ecx;
            if (b.add(8).readS32() !== 800 || b.add(12).readS32() !== 600 ||
                b.add(16).readS32() !== 4 || b.add(20).readS32() !== 1600)
                throw Error('Unexpected display format');
            capture = {pixels: b.add(32).readPointer().readByteArray(960000),
                       player: bounds(actor), thread: this.threadId};
            pending = false;
        }
    });
    Interceptor.attach(at(0x42a550), {
        onEnter(args) {
            if (!capture || capture.thread !== this.threadId ||
                !this.returnAddress.equals(at(0x42bb60))) return;
            if (args[0].toInt32() < 0) throw Error('DirectDraw presentation failed');
            send({frame: capture.player}, capture.pixels);
            capture = null;
        }
    });
}
