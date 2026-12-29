'use strict';

if (Process.arch !== 'ia32') throw Error('Expected x86');
const at = name => Process.mainModule.base.add(layout[name] - 0x400000);
const depths = [1, 2, 4, 8, 16, 24, 32];
const results = [];
const page = Process.pageSize;
const allocation = Memory.alloc(3 * page);
const buffer = allocation.add(page);
if (!Memory.protect(allocation, page, '---') || !Memory.protect(buffer.add(page), page, '---'))
    throw Error('Could not protect guard pages');

function check(actual, expected, what) {
    if (actual !== expected) throw Error(what + ': got ' + actual + ', expected ' + expected);
}

function checkBytes(ptr, expected, label) {
    const bytes = new Uint8Array(ptr.readByteArray(expected.length));
    for (let i = 0; i < bytes.length; ++i)
        if (bytes[i] !== expected[i]) check(bytes[i], expected[i], label + ' byte ' + i);
}

// Model the stored bits independently of the original and VC8 address calculations.
function pixel(bytes, row, x, bits, value) {
    const offset = row + Math.floor(x * bits / 8);
    if (bits < 8) {
        const shift = 8 - bits - x * bits % 8;
        const mask = (1 << bits) - 1;
        if (value !== undefined)
            bytes[offset] = (bytes[offset] & ~(mask << shift)) | ((value & mask) << shift);
        return (bytes[offset] >> shift) & mask;
    }
    let result = 0;
    for (let i = 0; i < bits / 8; ++i) {
        if (value !== undefined) bytes[offset + i] = value >>> (i * 8);
        result += bytes[offset + i] * 256 ** i;
    }
    return result;
}

for (const bits of depths) {
    const read = new NativeFunction(at('Read' + bits), 'uint',
        ['int', 'int', 'int', 'pointer'], 'mscdecl');
    const write = new NativeFunction(at('Write' + bits), 'void',
        ['int', 'int', 'uint', 'int', 'pointer'], 'mscdecl');
    const width = 19;
    const pitch = Math.ceil(width * bits / 8);
    const colors = [0, 0xffffffff, 0x80000000, 0x01234567, 0xfedcba98, 0x00ff00ff];
    for (const sign of [-1, 1]) for (let padding = 0; padding < 4; ++padding) {
        const stride = sign * (pitch + padding);
        for (let alignment = 0; alignment < 4; ++alignment) {
            const start = 16 + alignment + (sign < 0 ? -2 * stride : 0);
            const expected = new Uint8Array(32 + alignment + 3 * Math.abs(stride));
            for (let i = 0; i < expected.length; ++i) expected[i] = 19 + 79 * i + (i >> 2);
            buffer.writeByteArray(expected.buffer);
            const plane = buffer.add(start);
            for (let y = 0; y < 3; ++y) for (let x = 0; x < width; ++x) {
                const label = bits + 'bpp ' + x + ',' + y + ' stride ' + stride + ' align ' + alignment;
                const row = start + stride * y;
                const before = read(x, y, stride, plane);
                check(before, pixel(expected, row, x, bits), label + ' read');
                checkBytes(buffer, expected, label + ' after read');
                const color = colors[(x + y + padding + alignment) % colors.length];
                write(x, y, color, stride, plane);
                const stored = pixel(expected, row, x, bits, color);
                checkBytes(buffer, expected, label + ' after write');
                const after = read(x, y, stride, plane);
                check(after, stored, label + ' readback');
                results.push(before, after);
            }
        }
    }

    // Both ends abut inaccessible memory. In particular a 24-bit load/store
    // must not touch a fourth byte. Cover every packed slot, old byte and index.
    const size = Math.ceil(bits / 8);
    const expected = new Uint8Array(size);
    for (const edge of [buffer, buffer.add(page - size)]) {
        const slots = Math.max(1, 8 / bits);
        for (let old = 0; old < 256; ++old) for (let x = 0; x < slots; ++x) {
            for (let index = 0; index < (bits < 8 ? 1 << bits : 1); ++index) {
                expected.fill(old);
                edge.writeByteArray(expected.buffer);
                const color = bits < 8 ? ((-1 << bits) | index) >>> 0 : 0x123456ff - old;
                const before = read(x, 0, size, edge);
                check(before, pixel(expected, 0, x, bits), bits + ' bit edge read');
                write(x, 0, color, size, edge);
                const stored = pixel(expected, 0, x, bits, color);
                checkBytes(edge, expected, bits + ' bit edge write');
                const after = read(x, 0, size, edge);
                check(after, stored, bits + ' bit edge readback');
                results.push(before, after);
            }
        }
    }
}

// Exercise the real table consumers separately. The nonvirtual accessors
// borrow an IDSImage descriptor and its contiguous palette and color plane.
const member = (name, result, ...args) =>
    new NativeFunction(at(name), result, ['pointer', ...args], 'thiscall');
const readPixel = member('ReadPixel', 'uint', 'int', 'int');
const writePixel = member('WritePixel', 'uint8', 'int', 'int', 'uint');
const readColor = member('ReadColor', 'pointer', 'pointer', 'int', 'int');
const writeColor = member('WriteColor', 'uint8', 'int', 'int', 'uint');
const image = Memory.alloc(0x48);
const out = Memory.alloc(4);
const rawCases = results.length / 2;
for (const [format, bits] of depths.entries()) {
    const count = bits <= 8 ? 1 << bits : 0;
    const stride = 3 + Math.ceil(17 * bits / 8);
    const data = buffer.add(16);
    const expected = new Uint8Array(32 + 4 * count + 2 * stride);
    const palette = new Uint32Array(expected.buffer, 16, count);
    expected.fill(0xa5);
    for (let i = 0; i < count; ++i) palette[i] = 0x80000000 + i * 0x010101;
    buffer.writeByteArray(expected.buffer);
    image.add(4).writeS32(17);
    image.add(8).writeS32(2);
    image.add(0x0c).writeS32(format);
    image.add(0x10).writeS32(stride);
    image.add(0x1c).writePointer(data);
    image.add(0x34).writeS32(count);
    for (let i = 0; i < (count || 32); ++i) {
        const x = i % 17, y = i % 2, row = 16 + count * 4 + y * stride;
        const input = (0xf7000000 + 0x010101 * i) >>> 0;
        const stored = pixel(expected, row, x, bits, input);
        check(writePixel(image, x, y, input), 1, 'WritePixel success');
        checkBytes(buffer, expected, 'WritePixel');
        const raw = readPixel(image, x, y);
        check(raw, stored, 'ReadPixel');
        if (!readColor(image, out, x, y).equals(out)) throw Error('ReadColor result ownership');
        const color = out.readU32();
        check(color, count ? palette[raw] : raw, 'ReadColor');

        // Change just the blue channel. The nearest index must still be the
        // requested gray, irrespective of the incoming alpha byte.
        const wanted = count ? count - 1 - i : 0;
        const next = count ? ((palette[wanted] ^ 0xff000001) >>> 0) : (input ^ 0xffffffff) >>> 0;
        check(writeColor(image, x, y, next), 1, 'WriteColor success');
        const index = pixel(expected, row, x, bits, count ? wanted : next);
        checkBytes(buffer, expected, 'WriteColor');
        const result = readPixel(image, x, y);
        check(result, index, 'WriteColor readback');
        results.push(raw, color, result);
    }
}
send({rawCases, imageCases: (results.length - 2 * rawCases) / 3}, new Uint32Array(results).buffer);
