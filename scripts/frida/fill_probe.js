// Called before the display probe records the locked menu surface.
'use strict';
if (Process.arch !== 'ia32') throw Error('Expected x86');
const at = name => Process.mainModule.base.add(config.sites[name] - 0x400000);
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

const blocks = [];
function guarded() {
    const page = Process.pageSize;
    const block = Memory.alloc(3 * page);
    blocks.push(block);
    if (!Memory.protect(block, page, '---') || !Memory.protect(block.add(2 * page), page, '---'))
        throw Error('Could not protect the fill buffer');
    return block.add(page);
}

// Place the 1024-byte test window next to a protected page in the direction
// of travel. Check every byte outside the requested rows, including padding.
function exercise() {
    const plane = guarded(), replacement = config.dll ? guarded() : null;
    const seed = new Uint8Array(1024);
    for (let i = 0; i < seed.length; i++) seed[i] = (i * 197 + (i >> 4) * 13 + 19) & 255;
    const weights = [0, 0xffffff, 0x010101, 0xfefefe, 0x808080, 0x0000ff, 0xff0000,
                     0x00ff00, 0x3e84de, 0xd54300, 0x80807f, 0x0102ff, -1];
    const output = new File('cases.raw', 'wb');
    try {
        for (const f of functions) {
            for (const stride of [64, 59, -64, -57]) {
                const offset = stride < 0 ? 0 : Process.pageSize - seed.length;
                const src = plane.add(offset), dst = replacement && replacement.add(offset);
                const start = stride < 0 ? 864 : 67;
                for (const width of [1, 2, 5, 11]) {
                    const writable = new Uint8Array(seed.length);
                    const rows = f.mode === 0 ? width : f.mode === 1 ? 1 : 7;
                    for (let y = 1; y <= rows; y++) {
                        const first = start + stride * y + 2 * f.bytes;
                        writable.fill(1, first, first + f.bytes * (f.mode === 0 ? 1 : width));
                    }
                    for (const alpha of weights) {
                        const color = (0x9185fc25 + cases * 0x76d1a3) >>> 0;
                        const prefix = f.mode === 2 ? [box(2, 1, 2 + width, 8)]
                            : [2, 1, f.mode === 0 ? 1 + width : 2 + width];
                        src.writeByteArray(seed.buffer);
                        f.run(...prefix, src.add(start), stride, color, alpha);
                        const data = src.readByteArray(seed.length);
                        const result = new Uint8Array(data);
                        for (let i = 0; i < result.length; i++)
                            if ((!alpha || !writable[i]) && result[i] !== seed[i])
                                throw Error([f.name, stride, width, alpha] + ' guard byte ' + i);
                        if (dst) {
                            dst.writeByteArray(seed.buffer);
                            f.native(...prefix, dst.add(start), stride, color, alpha);
                            equal([f.name, stride, width, alpha], data, dst.readByteArray(seed.length));
                        }
                        output.write(data);
                        cases++;
                    }
                }
            }
        }
        // Fully transparent operations must return before accessing either
        // the missing plane or, for rectangle fills, the missing bounds.
        for (const f of functions) {
            const prefix = f.mode === 2 ? [NULL] : [0, 0, 1];
            f.run(...prefix, NULL, 64, 0xffffff, 0);
            if (f.native) f.native(...prefix, NULL, 64, 0xffffff, 0);
            cases++;
        }
    } finally { output.close(); }
}

let ready = false, dll;
const init = Interceptor.attach(at('blendInit'), {
    onLeave() {
        init.detach();
        const table = at('blend').readPointer();
        if (table.isNull()) throw Error('Blend table not initialized');
        if (config.dll) {
            dll = Module.load(config.dll);
            new NativeFunction(dll.getExportByName('UseBlendTable'), 'void', ['pointer'], 'mscdecl')(table);
        }
        config.fills.forEach((name, i) => {
            const mode = Math.floor(i / 3), types = mode === 2 ? rect : line;
            const run = new NativeFunction(at(name), 'void', types, 'mscdecl');
            const native = dll && new NativeFunction(dll.getExportByName(name), 'void', types, 'mscdecl');
            functions.push({mode, name, types, run, native, bytes: 2 + i % 3, calls: 0});
        });
        exercise();
        ready = true;
    }
});

function method(address, result, ...types) {
    return new NativeFunction(address, result, ['pointer', ...types], {abi: 'thiscall', traps: 'none'});
}
const newImage = new NativeFunction(at('image'), 'pointer', []);
const cast = method(at('cast'), 'pointer', 'uint');
const allocate = method(at('allocate'), 'void', 'int', 'int', 'int', 'int', 'int');
const colorPlane = method(at('color'), 'pointer');
const blit = method(at('blit'), 'void', 'pointer', 'pointer', 'pointer', 'pointer');

// Sample a pixel changed by each operation that the other two operations
// leave untouched. Check that the conversion reaches the final menu.
function paint(depth, pixels, pitch, left, top, samples) {
    function draw(index, x, y, ...args) {
        const f = functions[index + depth];
        const pixel = pixels.add((top + y) * pitch + (left + x) * f.bytes);
        const rgb565 = () => depth === 0 ? pixel.readU16() :
            ((pixel.add(2).readU8() >> 3) << 11) |
            ((pixel.add(1).readU8() >> 2) << 5) | (pixel.readU8() >> 3);
        const before = rgb565();
        f.run(...args);
        const after = rgb565();
        if (before === after) throw Error(f.name + ' did not paint its swatch');
        samples.push([19 + x, 563 - 27 * depth + y, after, f.name]);
        if (!dll) f.calls++;
    }
    [0x214668, 0xffba24, 0x33b5a3, 0xb44c74].forEach((color, i) => {
        const x = left + 27 * i;
        draw(6, 27 * i + 1, 1, box(x, top, x + 24, top + 23), pixels, pitch, color,
             i ? 0x9fe0d4 : 0xffffff);
        draw(3, 27 * i + 1, 0, x, top, x + 24, pixels, pitch, 0xeeeeee, 0xaaffff);
        draw(0, 27 * i, 1, x, top + 1, top + 23, pixels, pitch, 0xeeeeee, 0xffffff);
    });
}

// The live surface is RGB565. Draw the other depths in real CDSImage
// surfaces and let the game's format dispatch convert both rows for display.
function swatches(buffer, pixels) {
    const samples = [];
    paint(0, pixels, 1600, 19, 563, samples);
    for (const depth of [1, 2]) {
        const object = newImage();
        try {
            const image = cast(object, 13);
            allocate(image, 108, 23, 4 + depth, 0, -1);
            const pitch = image.add(16).readS32(), plane = colorPlane(image);
            if (pitch !== 108 * (depth + 2)) throw Error('Unexpected image pitch');
            plane.writeByteArray(new Uint8Array(pitch * 23).fill(0x31).buffer);
            paint(depth, plane, pitch, 0, 0, samples);
            const y = 563 - 27 * depth;
            blit(buffer.add(4), box(19, y, 127, y + 23), image, NULL, NULL);
        } finally {
            method(object.readPointer().add(8).readPointer(), 'void')(object);
        }
    }
    for (const [x, y, value, name] of samples)
        if (pixels.add(1600 * y + x * 2).readU16() !== value)
            throw Error(name + ' missing from the menu at ' + x + ', ' + y);
}

Interceptor.attach(at('unlock'), {
    onEnter() {
        if (!ready || !this.returnAddress.equals(at('render').add(0x10a))) return;
        const buffer = this.context.ecx;
        const menu = buffer.sub(0x7c).add(0x280).readPointer();
        if (menu.isNull() || !menu.readPointer().equals(at('menu'))) return;
        if ([800, 600, 4, 1600].some((v, i) => buffer.add(8 + i * 4).readS32() !== v))
            throw Error('Expected the windowed 800x600 RGB565 backbuffer');
        ready = false;
        const pixels = buffer.add(32).readPointer();
        const before = pixels.readByteArray(960000);
        swatches(buffer, pixels);
        if (dll) {
            const reference = pixels.readByteArray(960000);
            pixels.writeByteArray(before);
            for (const f of functions) {
                f.hook = new NativeCallback(function (...args) {
                    f.calls++;
                    f.native(...args);
                }, 'void', f.types, 'mscdecl');
                Interceptor.replaceFast(at(f.name), f.hook);
            }
            Interceptor.flush();
            swatches(buffer, pixels);
            equal('menu', reference, pixels.readByteArray(960000));
        }
        const actual = pixels.readByteArray(960000);
        const live = functions.map(f => f.calls);
        if (live.some(n => n !== 4)) throw Error('Wrong call counts ' + live.join(','));
        if (Checksum.compute('sha256', before) === Checksum.compute('sha256', actual))
            throw Error('Empty swatch test');
        send({event: 'fills', cases, compared: dll ? compared : undefined,
              live, frame: Checksum.compute('sha256', actual)});
    }
});
Interceptor.flush();
