// cfg contains RVAs in the current executable, resolved before loading the probe.
const image = Process.mainModule;
const addr = x => image.base.add(x);
const rva = p => p.isNull() ? null : p.sub(image.base).toUInt32();
const order = [], writes = [], registered = [], dispatched = [];

function chain(node, next) {
    const result = [], seen = new Set();
    while (!node.isNull()) {
        const x = rva(node);
        if (x >= image.size || seen.has(x))
            throw Error('Invalid registry chain at ' + node);
        seen.add(x);
        result.push(node);
        node = node.add(next).readPointer();
    }
    return result;
}

function index() {
    const out = [];
    for (let i = 0; i < 4096; i++) {
        const p = addr(cfg.lookup + 4 * i).readPointer();
        if (!p.isNull()) out.push([i, rva(p)]);
    }
    return out;
}

function snapshot() {
    const classes = chain(addr(cfg.classes).readPointer(), 0).map(c => [
        rva(c), rva(c.add(4).readPointer()), c.add(8).readU32(), rva(c.add(12).readPointer()),
        chain(c.add(16).readPointer(), 8).map(l =>
            [rva(l), rva(l.readPointer()), rva(l.add(4).readPointer())])
    ]);
    const interfaces = chain(addr(cfg.interfaces).readPointer(), 0).map(i =>
        [rva(i), i.add(4).readU32()]);
    const cache = index();
    // Install linked vtables on scratch storage. The getters, casts and owner
    // methods only need the vptrs, so this avoids constructing device owners.
    const obj = Memory.alloc(8192);
    const returns = [0, 0];
    function ownerCall(receiver, slot) {
        const method = receiver.readPointer().add(4 * slot).readPointer();
        return new NativeFunction(method, 'pointer', ['pointer'], 'thiscall')(receiver);
    }
    const cast = new NativeFunction(addr(cfg.tryCast), 'pointer', ['pointer', 'uint'], 'thiscall');
    const matrix = [];
    for (const {name, getter, offsets, slot} of cfg.tables) {
        obj.writePointer(addr(offsets[0]));
        if (rva(obj.readPointer().readPointer()) !== getter) throw Error('Wrong getter ' + name);
        const owner = ownerCall(obj, 0);
        // ID 16 is a gap. The high bits in the other ID must not truncate to ID 1.
        for (const id of [16, 0x10001]) {
            if (!cast(obj, id).isNull()) throw Error('Unexpected interface ' + id + ' on ' + name);
        }
        const hits = [];
        for (const [, id] of interfaces) {
            const p = cast(obj, id);
            if (!p.isNull()) {
                const offset = p.sub(obj).toUInt32();
                if (!offset || offset > 8188 || offset % 4 || !(offset in offsets))
                    throw Error('Invalid cast offset ' + offset + ' on ' + name);
                p.writePointer(addr(offsets[offset]));
                if (!ownerCall(p, 1).equals(obj)) throw Error('Wrong owner ' + name + ' ID ' + id);
                returns[1]++;
                hits.push([id, offset]);
            }
        }
        const concrete = !owner.add(12).readPointer().isNull();
        if (Boolean(slot) !== (concrete && hits.length === 0)) throw Error('Owner slot ' + name);
        if (slot) {
            if (!ownerCall(obj, slot).equals(obj)) throw Error('Wrong primary owner ' + name);
            returns[0]++;
        }
        matrix.push([rva(owner), hits]);
    }
    send({phase: 'main', order, classes, interfaces, cache, matrix, writes, registered, returns});
}

for (const type of ['class', 'interface', 'link']) {
    Interceptor.attach(addr(cfg[type]), {onEnter() { order.push([type, rva(this.context.ecx)]); }});
}
Interceptor.attach(addr(cfg.write), {onEnter(args) { writes.push(rva(args[0])); }});
Interceptor.attach(addr(cfg.atexit), {onEnter(args) { registered.push(rva(args[0])); }});
// VC8 doexit loads the current onexit table cursor from [ebp-1c] before each call.
Interceptor.attach(addr(cfg.dispatch), function () {
    dispatched.push(rva(this.context.ebp.sub(0x1c).readPointer().readPointer()));
});
function park() {
    recv('stop', () => {}).wait();
}

Interceptor.attach(addr(cfg.main), {onEnter() {
    try {
        snapshot();
    } catch (error) {
        send({phase: 'failed', reason: String(error)});
        park();
    }
}});
Interceptor.attach(addr(cfg.created), {onEnter() {
    // Keep the game thread parked before device startup. Run _cexit outside
    // this interceptor so Frida can observe the nested CRT dispatch loop.
    setImmediate(() => {
        const cache = index();
        new NativeFunction(addr(cfg.cexit), 'void', [], {traps: 'all'})();
        send({phase: 'created', cache, writes, dispatched});
    });
    park();
}});
Interceptor.flush();
