'use strict';
const at = name => Process.mainModule.base.add(sites[name]);
const factory = name => new NativeFunction(at(name), 'pointer', [], {traps: 'none'});
function method(address, result, ...types) {
    return new NativeFunction(address, result, ['pointer', ...types], {abi: 'thiscall', traps: 'none'});
}
function call(object, slot, result, types, ...args) {
    const address = object.readPointer().add(4 * slot).readPointer();
    return method(address, result, ...types)(object, ...args);
}
const cast = method(at('cast'), 'pointer', 'uint');
const newBmp = factory('bmp'), newImage = factory('image'), newStream = factory('stream');
const init = method(at('init'), 'void', 'int', 'int');
const buffer = method(at('buffer'), 'pointer');
const palette = method(at('palette'), 'pointer');
const color = method(at('color'), 'pointer');
const allocate = method(at('allocate'), 'void', 'int', 'int', 'int', 'int', 'int');
const save = new NativeFunction(at('save'), 'void', ['pointer', 'pointer'], {abi: 'thiscall', traps: 'all'});
const blit = method(at('blit'), 'void', 'pointer', 'pointer', 'pointer', 'pointer');
const fill = new NativeFunction(Process.getModuleByName('msvcrt.dll').getExportByName('memset'),
    'pointer', ['pointer', 'int', 'uint']);
const release = object => call(object, 2, 'void', []);
const tell = io => call(io, 8, 'int64', []).toNumber();
const seek = (io, offset) => call(io, 10, 'void', ['int64', 'int'], int64(offset), 0);

function streamWith(bytes, capacity) {
    const obj = newStream();
    init(obj, capacity, 0);
    fill(buffer(obj), 0x7d, capacity);
    const io = cast(obj, 7);
    const data = Memory.alloc(bytes.length);
    data.writeByteArray(bytes);
    call(io, 5, 'void', ['pointer', 'uint'], data, bytes.length);
    return {obj, io};
}

// Keep the full planes, including unpainted margins and scanline padding.
const binary = new File('capture.raw', 'wb');
let backBuffer, presented;
function capture(data, size) {
    if (!size) return;
    if (size < 0 || size > 1024 * 1024 || data.isNull()) throw Error('bad range ' + size);
    binary.write(data.readByteArray(size));
}
function snapshot(image, c) {
    const [w, h, format, pitch, colors] = [4, 8, 12, 16, 52].map(i => image.add(i).readS32());
    if (w !== c.width || h !== c.height || pitch < 1 || pitch > 4 * w + 3)
        throw Error('invalid image dimensions or stride');
    capture(palette(image), colors > 0 && colors <= 256 ? colors * 4 : 0);
    capture(color(image), pitch * h);
    const target = cast(newImage(), 13);
    try {
        allocate(target, w + 4, h + 4, 4, 0, -1);
        const renderPitch = target.add(16).readS32();
        if (renderPitch !== ((2 * (w + 4) + 3) & ~3)) throw Error('RGB565 stride');
        const area = Memory.alloc(16);
        [2, 2, w + 2, h + 2].forEach((value, i) => area.add(4 * i).writeS32(value));
        fill(color(target), 0x31, renderPitch * (h + 4));
        blit(target, area, image, NULL, NULL);
        capture(color(target), renderPitch * (h + 4));
        const [x, y] = c.tiles.shift();
        [x, y, x + w + 4, y + h + 4].forEach((value, i) => area.add(4 * i).writeS32(value));
        blit(backBuffer, area, target, NULL, NULL);
        return [w, h, format, pitch, colors];
    } finally { release(target); }
}

let heapFill, allocations;
function exercise(c, fills) {
    const object = newBmp(), image = cast(object, 13), serial = cast(object, 6);
    if (!image.equals(object.add(4)) || !serial.equals(object.add(0x54)) ||
        !serial.readPointer().add(16).readPointer().equals(at('load')) ||
        !serial.readPointer().add(20).readPointer().equals(at('save')))
        throw Error('unexpected BMP interfaces or stream callbacks');
    try {
        if (c.packed) {
            allocate(image, c.width, c.height, c.format, 1, -1);
            if (image.add(16).readS32() * c.height !== c.input.length) throw Error('packed size');
            if (c.palette.length) palette(image).writeByteArray(c.palette);
            color(image).writeByteArray(c.input);
        } else {
            const source = streamWith(c.input, c.input.length);
            try {
                seek(source.io, c.offset);
                call(serial, 4, 'void', ['pointer'], source.io);
                if (tell(source.io) !== c.input.length) throw Error('input position');
            } finally { release(source.io); }
        }
        const states = [snapshot(image, c)];
        const output = streamWith([10, 12, 14, 16, 18], c.length + 16);
        try {
            const align = image.add(16).readU32() % 4 !== 0;
            const convert = c.format === 4 || c.format === 6;
            for (const pattern of fills) {
                seek(output.io, 5);
                fill(buffer(output.obj).add(5), 0x7d, c.length - 5);
                heapFill = pattern;
                allocations = 0;
                save(serial, output.io);
                heapFill = undefined;
                if (allocations !== Number(align) + Number(convert))
                    throw Error('unexpected number of temporary BMP buffers: ' + allocations);
                if (tell(output.io) !== c.length || call(output.io, 7, 'int64', []).toNumber() !== c.length)
                    throw Error('output position or length');
                capture(buffer(output.obj), c.length + 16);
            }
            // A reduced palette is serialized with biClrUsed=0. Loading it
            // again would request the full default palette from the stream.
            if (!c.custom) {
                const restored = newBmp();
                try {
                    seek(output.io, 5);
                    call(cast(restored, 6), 4, 'void', ['pointer'], output.io);
                    if (tell(output.io) !== c.length) throw Error('round-trip position');
                    states.push(snapshot(cast(restored, 13), c));
                } finally { release(restored); }
            }
        } finally { release(output.io); }
        return states;
    } finally { release(object); }
}

// Draw all guarded images while the normal windowed backbuffer is locked.
const start = Interceptor.attach(at('unlock'), {
    onEnter() {
        if (!this.returnAddress.equals(at('render').add(0x10a))) return;
        const buffer = this.context.ecx, app = buffer.sub(0x7c);
        if (!app.add(0xe4).readU8()) throw Error('enable Windowed as described in trace_leaf.sh');
        if ([800, 600, 4, 1600].some((v, i) => buffer.add(8 + i * 4).readS32() !== v))
            throw Error('expected 800x600 RGB565');
        start.detach();
        backBuffer = buffer.add(4);
        fill(color(backBuffer), 0x31, 960000);
        const results = [];
        // Run outside the unlock hook so Frida observes nested allocations.
        // Keep the game thread paused with its real backbuffer locked.
        setImmediate(() => {
            const tid = Process.getCurrentThreadId();
            const watcher = Interceptor.attach(at('heap'), {
                onEnter(args) {
                    if (this.threadId === tid && heapFill !== undefined) this.bytes = args[0].toUInt32();
                },
                onLeave(result) {
                    if (!this.bytes) return;
                    fill(result, heapFill, this.bytes);
                    ++allocations;
                }
            });
            Interceptor.flush();
            try {
                const {cases, fills} = JSON.parse(File.readAllText('inputs.json'));
                for (const c of cases) {
                    try { results.push(exercise(c, fills)); }
                    catch (error) { throw Error('case ' + results.length + ': ' + error.stack); }
                }
            } finally { watcher.detach(); binary.close(); }
            send('rendered');
        });
        recv('present', () => {}).wait();
        presented = {app, results, pixels: color(backBuffer).readByteArray(960000)};
    }
});
Interceptor.attach(at('blitResult'), {
    onEnter(args) {
        if (!presented || !this.returnAddress.equals(at('flush').add(0x80))) return;
        const {app, results, pixels} = presented;
        if (!this.context.ecx.equals(app) || args[0].toInt32() < 0) throw Error('presentation failed');
        send({results, frame: 1, x: app.add(0xcc).readS32(), y: app.add(0xd0).readS32()}, pixels);
        recv('captured', () => {}).wait();
        presented = null;
    }
});
Interceptor.flush();
