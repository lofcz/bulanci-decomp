'use strict';

const base = Process.mainModule.base;
const callbacks = new Map();
const dll = Module.load(dllPath);
const getTable = new NativeFunction(dll.getExportByName('GetTable'), 'pointer', ['uint'], 'mscdecl');
const recordSize = 4352;
const types = ['pointer', 'pointer', 'pointer', 'pointer', 'int', 'int', 'pointer'];
const tails = [
    ['pointer'], ['uint'], ['uint', 'uint'], ['uint', 'pointer', 'int'],
    ['uint', 'pointer', 'int', 'uint']
];

function run(data) {
    if (Process.arch !== 'ia32' || data.byteLength % recordSize)
        throw Error('Expected whole records and the original x86 build');
    const lut = base.add(layout.lut).readPointer();
    if (lut.isNull() || lut.add(510 * 256 * 2 + 510).readS16() !== 255 ||
        lut.add(510).readS16() !== -255)
        throw Error('The game blend table is not initialized');
    if (!callbacks.size) {
        new NativeFunction(dll.getExportByName('UseBlendTable'), 'void',
            ['pointer'], 'mscdecl')(lut);
        const check = new NativeFunction(dll.getExportByName('CompareImages'), 'int',
            ['pointer'], 'mscdecl');
        const cases = check(base.add(layout.dispatch));
        if (cases !== 212)
            throw Error('Image dispatch mismatch at case ' + (-cases));
        send({type:'progress', step:cases + ' image dispatch cases passed'});
    }
    const buffer = Memory.alloc(data.byteLength * 2);
    buffer.writeByteArray(data);
    buffer.add(data.byteLength).writeByteArray(data);
    for (let offset = 0; offset < data.byteLength * 2; offset += recordSize) {
        const r = buffer.add(offset);
        const slot = r.add(32).readU32();
        const mode = Math.floor(slot / 64);
        if (!callbacks.has(slot)) {
            const address = base.add(layout.grids[mode] + (slot % 64) * 4).readPointer();
            const rva = address.sub(base).toUInt32();
            if (layout.targets ? rva !== layout.targets[slot] : rva < 0x3ce50 || rva >= 0x45740)
                throw Error('Unexpected raster slot ' + slot);
            const rebuilt = getTable(mode).add((slot % 64) * 4).readPointer();
            const signature = types.concat(tails[mode]);
            callbacks.set(slot, [address, rebuilt].map(fn =>
                new NativeFunction(fn, 'void', signature, 'mscdecl')));
        }
        const args = [r, r.add(16), r.add(r.add(36).readU32()), r.add(r.add(40).readU32()),
            r.add(44).readS32(), r.add(48).readS32(), r.add(2112)];
        const opacity = r.add(56).readU32();
        if (mode === 0) {
            args.push(r.add(3136));
        } else {
            args.push(r.add(52).readU32());
            if (mode >= 3) {
                const pitch = r.add(60).readS32();
                args.push(r.add(4160 + (pitch < 0 ? -5 * pitch : 0)), pitch);
            }
            if (mode === 2 || mode === 4)
                args.push(opacity);
        }
        callbacks.get(slot)[offset < data.byteLength ? 0 : 1](...args);
    }
    return buffer.readByteArray(data.byteLength * 2);
}
