// Test the decoded render paths only in the pinned x86 game started by fill_probe.py.
if (Process.arch !== 'ia32') throw Error('Expected x86');
const at = va => Process.mainModule.base.add(va - 0x400000);
const addresses = [0x445740, 0x445900, 0x445a70, 0x445bd0, 0x445da0,
                   0x445f10, 0x446060, 0x446250, 0x4463e0];
const functions = [];
const line = ['int', 'int', 'int', 'pointer', 'int', 'uint', 'int'];
const rect = ['pointer', 'pointer', 'int', 'uint', 'int'];
const bounds = Memory.alloc(16);
let cases = 0, compared = 0;

function box(left, top, right, bottom) {
    [left, top, right, bottom].forEach((value, i) => bounds.add(4 * i).writeS32(value));
    return bounds;
}

function equal(name, reference, result) {
    const a = new Uint8Array(reference), b = new Uint8Array(result);
    if (a.length !== b.length) throw Error(name + ' length mismatch');
    for (let i = 0; i < a.length; i++) {
        if (a[i] !== b[i]) throw Error(name + ' byte ' + i + ', expected ' + a[i] + ', got ' + b[i]);
    }
    compared += a.length;
}

// Include pitch padding and guard bytes on both sides, unaligned rows,
// odd widths, independently weighted channels and bottom-up surfaces.
function exercise() {
    const src = Memory.alloc(1024), dst = Memory.alloc(1024);
    const seed = new Uint8Array(1024);
    for (let i = 0; i < seed.length; i++) seed[i] = (i * 197 + (i >> 4) * 13 + 19) & 255;
    const weights = [0, 0xffffff, 0x010101, 0xfefefe, 0x808080, 0x0000ff, 0xff0000,
                     0x00ff00, 0x3e84de, 0xd54300, 0x80807f, 0x0102ff, -1];
    for (const f of functions) {
        for (const stride of [64, 59, -64, -57]) {
            for (const width of [1, 2, 5, 11]) {
                for (const alpha of weights) {
                    const start = stride < 0 ? 864 : 67;
                    const color = (0x9185fc25 + cases * 0x76d1a3) >>> 0;
                    src.writeByteArray(seed.buffer);
                    dst.writeByteArray(seed.buffer);
                    const prefix = f.mode === 2 ? [box(2, 1, 2 + width, 8)]
                        : [2, 1, f.mode === 0 ? 1 + width : 2 + width];
                    f.original(...prefix, src.add(start), stride, color, alpha);
                    f.native(...prefix, dst.add(start), stride, color, alpha);
                    equal([f.name, stride, width, alpha], src.readByteArray(1024), dst.readByteArray(1024));
                    cases++;
                }
            }
        }
    }
}

let ready = false, capture = null, owner = null, dll;
const init = Interceptor.attach(at(0x446550), {
    onLeave() {
        init.detach();
        const table = at(0x4b84f8).readPointer();
        if (table.isNull()) throw Error('Blend table not initialized');
        dll = Module.load(dllPath);
        new NativeFunction(dll.getExportByName('UseBlendTable'), 'void', ['pointer'], 'mscdecl')(table);
        addresses.forEach((va, i) => {
            const mode = Math.floor(i / 3);
            const name = 'Fill' + ['Column', 'Span', 'Rect'][mode] + [16, 24, 32][i % 3];
            const types = mode === 2 ? rect : line;
            const original = new NativeFunction(at(va), 'void', types, 'mscdecl');
            const native = new NativeFunction(dll.getExportByName(name), 'void', types, 'mscdecl');
            functions.push({mode, name, va, types, original, native, calls: 0});
        });
        exercise();
        ready = true;
    }
});

// Render the same swatches twice on the same live locked menu surface.
// The game presents the second result after returning from UnlockSurface.
function swatches(pixels) {
    const colors = [0x214668, 0xffba24, 0x33b5a3, 0xb44c74];
    colors.forEach((color, i) => {
        const x = 19 + 27 * i;
        functions[6].original(box(x, 563, x + 24, 586), pixels, 1600, color, i ? 0x9fe0d4 : 0xffffff);
        functions[3].original(x, 563, x + 24, pixels, 1600, 0xeeeeee, 0xaaffff);
        functions[0].original(x, 564, 586, pixels, 1600, 0xeeeeee, 0xffffff);
    });
}

Interceptor.attach(at(0x429930), {
    onEnter() {
        if (!ready || !this.returnAddress.equals(at(0x42bd0a))) return;
        const buffer = this.context.ecx;
        const menu = buffer.sub(0x7c).add(0x280).readPointer();
        if (menu.isNull() || !menu.readPointer().equals(at(0x4836b4))) return;
        if (buffer.add(8).readS32() !== 800 || buffer.add(12).readS32() !== 600 ||
            buffer.add(16).readS32() !== 4 || buffer.add(20).readS32() !== 1600)
            throw Error('Expected the windowed 800x600 RGB565 backbuffer');
        ready = false;
        const pixels = buffer.add(32).readPointer();
        const before = pixels.readByteArray(960000);
        swatches(pixels);
        const reference = pixels.readByteArray(960000);
        pixels.writeByteArray(before);
        for (const f of functions) {
            f.hook = new NativeCallback(function (...args) {
                f.calls++;
                f.native(...args);
            }, 'void', f.types, 'mscdecl');
            Interceptor.replaceFast(at(f.va), f.hook);
        }
        Interceptor.flush();
        swatches(pixels);
        const actual = pixels.readByteArray(960000);
        equal('menu', reference, actual);
        if ([0, 3, 6].some(i => functions[i].calls !== 4))
            throw Error('Wrong call counts ' + functions.map(f => f.calls).join(','));
        if (Checksum.compute('sha256', before) === Checksum.compute('sha256', actual))
            throw Error('Empty swatch test');
        capture = actual;
        owner = this.threadId;
    }
});

// Observe the call to HandleBlitResult at function entry. A hook on the
// caller's return path can perturb the saved registers in FlushDirtyRects.
Interceptor.attach(at(0x42a550), {
    onEnter(args) {
        if (!capture || owner !== this.threadId || !this.returnAddress.equals(at(0x42bb60))) return;
        if (args[0].toInt32() < 0) throw Error('Presentation failed');
        send({cases, compared, live: functions.reduce((n, f) => n + f.calls, 0),
              frame: Checksum.compute('sha256', capture)}, capture);
        capture = null;
    }
});
Interceptor.flush();
