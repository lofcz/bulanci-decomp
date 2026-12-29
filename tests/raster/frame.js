// Compare each original call with the probe on identical input, presenting
// the probe result. Keep the saved function pointers alive through the frame.
function run(actors) {
    const base = Process.mainModule.base;
    const table = base.add(0xb08c8);
    const changed = [];
    const counts = {};
    let buttons = 0, capture = null, thread = null, failed = false;
    const training = scenario === 'training';
    const dll = scenario === 'original' ? null : Module.load(dllPath);
    const getTable = dll && new NativeFunction(dll.getExportByName('GetTable'), 'pointer',
        ['uint'], 'mscdecl');
    let installed = false, rendered = false;

    function compare(index, original, rebuilt, args) {
        const [dst, , out, , , dp] = args;
        const bytes = index % 8 - 2;
        const left = dst.readS32(), top = dst.add(4).readS32();
        const width = dst.add(8).readS32() - left;
        const height = dst.add(12).readS32() - top;
        const span = (height - 1) * dp;
        const first = out.add(dp * top + left * bytes + Math.min(0, span));
        // The opaque 4-bit to BGR24 kernel also touches the byte after the run.
        const spill = index === 2 * 8 + 5 ? 1 : 0;
        const length = Math.abs(span) + width * bytes + spill;
        if (width <= 0 || height <= 0) throw Error('Empty dispatch');
        const before = first.readByteArray(length);
        original(...args);
        const expected = Checksum.compute('sha256', first.readByteArray(length));
        first.writeByteArray(before);
        rebuilt(...args);
        if (Checksum.compute('sha256', first.readByteArray(length)) !== expected)
            throw Error('Different destination at slot ' + index);
        counts[index] = (counts[index] || 0) + 1;
    }

    if (dll) {
        const tails = [['pointer'], ['uint'], ['uint','uint'],
                       ['uint','pointer','int'], ['uint','pointer','int','uint']];
        for (let i = 0; i < 320; ++i) {
            const cell = table.add(i * 4);
            const address = cell.readPointer();
            if (address.isNull()) continue;
            const sig = ['pointer','pointer','pointer','pointer','int','int','pointer']
                .concat(tails[Math.floor(i / 64)]);
            const original = new NativeFunction(address, 'void', sig, 'mscdecl');
            const target = getTable(Math.floor(i / 64)).add((i % 64) * 4).readPointer();
            const rebuilt = new NativeFunction(target, 'void', sig, 'mscdecl');
            const callback = new NativeCallback(function (...args) {
                try { compare(i, original, rebuilt, args); }
                catch (e) { failed = true; send({type:'failure', error:String(e)}); }
            }, 'void', sig, 'mscdecl');
            changed.push({cell, address, callback});
        }
        if (changed.length !== 112) throw Error('Unexpected game tables');
        function install() {
            if (installed) return;
            for (const entry of changed) entry.cell.writePointer(entry.callback);
            installed = true;
            send({type:"progress", step:"Installed callbacks"});
        }
        if (training) {
            Interceptor.attach(base.add(0x2bc00), { onEnter: install });
            Interceptor.attach(base.add(0x17640), {
                onEnter() { if (installed) rendered = true; }
            });
        } else {
            Interceptor.attach(base.add(0x265e0), { onLeave: install });
        }
    }

    if (!training) Interceptor.attach(base.add(0x56b0), { onLeave() { ++buttons; } });
    Interceptor.attach(base.add(0x29930), {
        onEnter() {
            if (capture || !this.returnAddress.equals(base.add(0x2bd0a))) return;
            if (training ? !rendered : !buttons) return;
            const buffer = this.context.ecx;
            const menu = buffer.sub(0x7c).add(0x280).readPointer();
            if (!training && (menu.isNull() || !menu.readPointer().equals(base.add(0x836b4)))) return;
            if (buffer.add(8).readS32() !== 800 || buffer.add(12).readS32() !== 600 ||
                buffer.add(16).readS32() !== 4 || buffer.add(20).readS32() !== 1600)
                throw Error('Expected 800 by 600 RGB565');
            for (const entry of changed) entry.cell.writePointer(entry.address);
            capture = buffer.add(32).readPointer().readByteArray(960000);
            thread = this.threadId;
        }
    });
    // HRESULT just after the DirectDraw blit in the windowed presentation path.
    Interceptor.attach(base.add(0x2bb58), {
        onEnter() {
            if (!capture || thread !== this.threadId) return;
            const hr = this.context.eax.toInt32();
            if (hr < 0 || failed || (dll && !Object.keys(counts).length))
                throw Error('Frame comparison or presentation failed');
            send({type:'result', buttons, actors, counts, hr}, capture);
            capture = null;
            thread = null;
        }
    });
}
// Defer the DLL and comparison hooks until the arena is actually rendering.
if (scenario === 'training') {
    let ready = false, actors = 0;
    Interceptor.attach(Process.mainModule.base.add(0x24610), {
        onEnter() {
            if (!ready) send({type:'menu'});
            ready = true;
        }
    });
    const enterArena = Interceptor.attach(Process.mainModule.base.add(0x17640), {
        onEnter() {
            if (actors === 0) send({type:"progress", step:"Actor rendered"});
            if (++actors === 20) {
                enterArena.detach();
                setImmediate(() => run(actors));
            }
        }
    });
    Interceptor.flush();
}
