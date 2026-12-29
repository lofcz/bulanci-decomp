// Compare each original call with the probe on identical input, presenting
// the probe result. Keep the saved function pointers alive through the frame.
function run(data) {
    const base = Process.mainModule.base;
    const table = base.add(0xb08c8);
    const changed = [];
    const counts = {};
    let buttons = 0, capture = null, thread = null, failed = false;
    const dll = data ? Module.load(String.fromCharCode(...new Uint8Array(data))) : null;
    const apply = dll && new NativeFunction(dll.getExportByName('Apply'), 'int',
        ['uint', 'pointer'], 'mscdecl');

    function compare(index, original, args) {
        const [dst, src, out, input, sp, dp, palette, key] = args;
        const mode = Math.floor(index / 64);
        const bytes = index % 8 - 2;
        const left = dst.readS32(), top = dst.add(4).readS32();
        const width = dst.add(8).readS32() - left;
        const height = dst.add(12).readS32() - top;
        const span = (height - 1) * dp;
        const first = out.add(dp * top + left * bytes + Math.min(0, span));
        // The opaque 4-bit to BGR24 kernel also touches the byte after the run.
        const spill = index === 2 * 8 + 5 ? 1 : 0;
        const length = Math.abs(span) + width * bytes + spill;
        const job = Memory.alloc(72);
        Memory.copy(job, dst, 16);
        Memory.copy(job.add(16), src, 16);
        job.add(32).writePointer(out);
        job.add(36).writePointer(input);
        job.add(40).writeS32(sp);
        job.add(44).writeS32(dp);
        job.add(48).writePointer(palette);
        if (!mode) job.add(52).writePointer(key);
        else job.add(56).writeU32(key);
        if (mode >= 3) {
            job.add(60).writePointer(args[8]);
            job.add(64).writeS32(args[9]);
        }
        if (mode === 2 || mode === 4) job.add(68).writeU32(args[args.length - 1]);

        const before = first.readByteArray(length);
        original(...args);
        const expected = Checksum.compute('sha256', first.readByteArray(length));
        first.writeByteArray(before);
        if (!apply(index, job) || Checksum.compute('sha256', first.readByteArray(length)) !== expected)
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
            const callback = new NativeCallback(function (...args) {
                try { compare(i, original, args); }
                catch (e) { failed = true; send({type:'failure', error:String(e)}); }
            }, 'void', sig, 'mscdecl');
            changed.push({cell, address, callback});
        }
        if (changed.length !== 112) throw Error('Unexpected game tables');
        Interceptor.attach(base.add(0x265e0), {
            onLeave() {
                for (const entry of changed) entry.cell.writePointer(entry.callback);
                send({type:'installed', slots:changed.length});
            }
        });
    }

    Interceptor.attach(base.add(0x56b0), { onLeave() { ++buttons; } });
    Interceptor.attach(base.add(0x29930), {
        onEnter() {
            if (!buttons || capture || !this.returnAddress.equals(base.add(0x2bd0a))) return;
            const buffer = this.context.ecx;
            const menu = buffer.sub(0x7c).add(0x280).readPointer();
            if (menu.isNull() || !menu.readPointer().equals(base.add(0x836b4))) return;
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
                throw Error('Menu comparison or presentation failed');
            send({type:'result', buttons, counts, hr}, capture);
            capture = null;
            thread = null;
        }
    });
}
