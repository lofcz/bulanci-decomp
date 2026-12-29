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
    // TryCast only calls the first virtual (GetObjectClassTable). Exercise the
    // real getters and adjustment callbacks without constructing device owners.
    const obj = Memory.alloc(8192), vt = Memory.alloc(4);
    obj.writePointer(vt);
    const cast = new NativeFunction(addr(cfg.tryCast), 'pointer', ['pointer', 'uint'], 'thiscall');
    const matrix = [];
    for (const getter of cfg.getters) {
        vt.writePointer(addr(getter));
        const owner = new NativeFunction(addr(getter), 'pointer', ['pointer'], 'thiscall')(obj);
        const hits = [];
        for (const [, id] of interfaces) {
            const p = cast(obj, id);
            if (!p.isNull()) {
                const offset = p.sub(obj).toUInt32();
                if (offset >= 8192) throw Error('Invalid cast offset ' + offset);
                hits.push([id, offset]);
            }
        }
        matrix.push([rva(owner), hits]);
    }
    send({phase: 'main', order, classes, interfaces, cache, matrix, writes, registered});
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
Interceptor.attach(addr(cfg.main), {onEnter: snapshot});
Interceptor.attach(addr(cfg.created), {onEnter() {
    const cache = index();
    // Keep the game thread parked before device startup. Run _cexit outside
    // this interceptor so Frida can observe the nested CRT dispatch loop.
    setImmediate(() => {
        new NativeFunction(addr(cfg.cexit), 'void', [], {traps: 'all'})();
        send({phase: 'created', cache, writes, dispatched});
    });
    recv('stop', () => {}).wait();
}});
Interceptor.flush();
