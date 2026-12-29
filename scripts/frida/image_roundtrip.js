"use strict";

// Run the same in-process test in each executable. All factories, streams,
// image references, palette conversions and rendering belong to that game.
if (Process.arch !== "ia32") throw Error("expected the x86 game");
const base = Process.mainModule.base;
const address = key => base.add(sites[key] - 0x400000);
const factory = key => new NativeFunction(address(key), "pointer", [], {traps: "none"});
const method = (site, result, ...types) =>
    new NativeFunction(site, result, ["pointer", ...types], {abi: "thiscall", traps: "none"});
function invoke(object, slot, result, types, ...args) {
    const target = object.readPointer().add(4 * slot).readPointer();
    return method(target, result, ...types)(object, ...args);
}
const checkedCast = method(address("cast"), "pointer", "uint");
const createImage = factory("image"), createFont = factory("font"), createStream = factory("stream");
const init = method(address("init"), "void", "int", "int");
const buffer = method(address("buffer"), "pointer");
const allocate = method(address("allocate"), "void", "int", "int", "int", "int", "int");
const blit = method(address("blit"), "void", "pointer", "pointer", "pointer", "pointer");
const layout = method(address("layout"), "void", "pointer", "pointer", "pointer", "pointer");
const teamColors = new NativeFunction(address("teamColors"), "void", ["pointer", "int"], {traps: "none"});
const crt = Process.getModuleByName("msvcrt.dll");
const compare = new NativeFunction(crt.getExportByName("memcmp"), "int", ["pointer", "pointer", "uint"]);
const fill = new NativeFunction(crt.getExportByName("memset"), "pointer", ["pointer", "int", "uint"]);

function box(left, top, right, bottom) {
    const rect = Memory.alloc(16);
    [left, top, right, bottom].forEach((value, i) => rect.add(i * 4).writeS32(value));
    return rect;
}

function sampleText(font, target, width, top) {
    const style = Memory.alloc(20);
    const palette = Memory.alloc(16);
    [0, 0x7ab5db, 0xa2d6e0, 0xfffdeb].forEach((color, i) => palette.add(i * 4).writeU32(color));
    style.writeU32(0x15); // Fit and center both axes.
    style.add(4).writeS32(1);
    style.add(8).writeS32(2);
    style.add(12).writePointer(palette);
    style.add(16).writeU32(0xffffffff);
    const bounds = box(2, top, width + 2, top + 60);
    const text = Memory.allocUtf16String("Bulanci 1.80\n\x01Start\tKonec");
    layout(font, text, bounds, target, style);
    return [0, 4, 8, 12].map(offset => bounds.add(offset).readS32());
}

function roundTrip(id, isFont, source, size, captures) {
    const owner = isFont ? createFont() : createImage();
    const image = checkedCast(owner, 13);
    const serial = checkedCast(owner, 6);
    const target = checkedCast(createImage(), 13);
    const input = createStream(), output = createStream();
    init(input, size, 0);
    init(output, size, 0);
    const reader = checkedCast(input, 7), writer = checkedCast(output, 7);
    try {
        invoke(reader, 5, "void", ["pointer", "uint"], source, size);
        invoke(reader, 10, "void", ["int64", "int"], int64(0), 0);
        invoke(serial, 4, "void", ["pointer"], reader);
        if (invoke(reader, 8, "int64", []).toNumber() !== size)
            throw Error(id + " did not consume the full resource");
        const width = image.add(4).readS32(), height = image.add(8).readS32();
        const format = image.add(12).readS32(), stride = image.add(16).readS32();
        const colors = image.add(52).readS32();
        const bytes = stride * height + (format < 4 ? colors * 4 : 0);
        const mask = image.add(32).readPointer();
        if (width <= 0 || height <= 0 || bytes <= 0 || bytes > size - 26 ||
                compare(image.add(28).readPointer(), source.add(26), bytes) ||
                mask.isNull() !== !source.add(25).readU8() ||
                (!mask.isNull() && compare(mask, source.add(26 + bytes), width * height)))
            throw Error(id + " palette, pixel or mask bytes differ after loading");

        // CBulPicture supplies its team's palette for indexed images stored
        // without local colors. Draw each variation on its own row.
        const variants = format < 4 && !colors ? 9 : 1; // Nine seeds at DAT_004aef24.
        const rows = (height + 4) * variants + (isFont ? 64 : 0);
        allocate(target, width + 4, rows, 4, 0, -1); // RGB565 with a two-pixel border.
        const pitch = target.add(16).readS32();
        const pixels = target.add(28).readPointer();
        fill(pixels, 0x31, pitch * rows);
        const options = Memory.alloc(20), palette = Memory.alloc(256 * 4);
        options.writeU32(8);
        options.add(16).writePointer(palette);
        for (let team = 0; team < variants; ++team) {
            if (variants > 1)
                teamColors(palette, team);
            const top = 2 + team * (height + 4);
            blit(target, box(2, top, width + 2, top + height), image, NULL, variants > 1 ? options : NULL);
        }
        const text = isFont ? sampleText(owner, target, width, height + 4) : null;
        captures.write(pixels.readByteArray(pitch * rows));

        invoke(serial, 5, "void", ["pointer"], writer);
        if (invoke(writer, 7, "int64", []).toNumber() !== size || compare(buffer(output), source, size))
            throw Error(id + " differs after rendering and serialization");
        return {id, isFont, width, height, rows, pitch, format, size, mask: !mask.isNull(), text, variants};
    } finally {
        for (const object of [reader, writer, target, image])
            invoke(object, 2, "void", []);
    }
}

// The first render runs after the resource registry, allocator and the
// lookup table used by the original masked blits have all been initialized.
const hook = Interceptor.attach(address("render"), {
    onLeave() {
        hook.detach();
        const records = File.readAllBytes("resources.bin");
        const input = Memory.alloc(records.byteLength);
        input.writeByteArray(records);
        const captures = new File("renders.raw", "wb");
        const results = [];
        try {
            for (let i = 0; i < records.byteLength; ) {
                const header = input.add(i);
                const id = header.readU32(), type = header.add(4).readU32(), size = header.add(8).readU32();
                try {
                    results.push(roundTrip(id, type === 54, header.add(12), size, captures));
                } catch (error) {
                    throw Error("resource " + id + " failed: " + error.stack);
                }
                i += 12 + size;
            }
        } finally {
            captures.close();
        }
        send(results);
    }
});
Interceptor.flush();
