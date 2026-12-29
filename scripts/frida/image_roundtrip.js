"use strict";

// Run the same in-process test in each executable. All factories, streams,
// image references, palette conversions and rendering belong to that game.
if (Process.arch !== "ia32") throw Error("expected the x86 game");
const base = Process.mainModule.base;
const address = key => base.add(sites[key]);
const factory = key => new NativeFunction(address(key), "pointer", [], {traps: "none"});
const method = (site, result, ...types) =>
    new NativeFunction(site, result, ["pointer", ...types], {abi: "thiscall", traps: "none"});
function invoke(object, slot, result, types, ...args) {
    const target = object.readPointer().add(4 * slot).readPointer();
    return method(target, result, ...types)(object, ...args);
}
const checkedCast = method(address("cast"), "pointer", "uint");
const createImage = factory("image"), createFont = factory("font"), createStream = factory("stream");
const createFlx = factory("flx"), createPlayer = factory("player"), createJpeg = factory("jpeg");
const createDsm = factory("dsm");
const addTrack = method(address("addTrack"), "void", "pointer");
const selectTrack = method(address("selectTrack"), "void", "int", "char");
const begin = method(address("begin"), "void");
const advance = method(address("advance"), "void");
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

function deserialize(owner, source, size) {
    const input = createStream();
    init(input, size, 0);
    const reader = checkedCast(input, 7);
    try {
        invoke(reader, 5, "void", ["pointer", "uint"], source, size);
        invoke(reader, 10, "void", ["int64", "int"], int64(0), 0);
        invoke(checkedCast(owner, 6), 4, "void", ["pointer"], reader);
        return invoke(reader, 8, "int64", []).toNumber();
    } finally {
        // Streaming sources retain their own reference to the reader.
        invoke(reader, 2, "void", []);
    }
}

function play(id, source, size, captures) {
    const file = createFlx(), player = createPlayer();
    const video = checkedCast(file, 14), target = checkedCast(createImage(), 13);
    try {
        const header = deserialize(file, source, size);
        if (header !== 36 || source.readU32() !== size)
            throw Error("invalid FLX header");
        addTrack(player, video);
        selectTrack(player, 0, 0);
        const entry = player.add(0x1c).readPointer();
        const image = player.add(0x30).readPointer();
        const width = image.add(4).readS32(), height = image.add(8).readS32();
        const format = image.add(12).readS32(), stride = image.add(16).readS32();
        const last = video.add(20).readU32(), loop = source.add(8).readU32();
        if (!entry.add(4).readPointer().equals(video) || !last || format !== 3 ||
                image.add(52).readS32() !== 256 || stride !== width)
            throw Error("unexpected video track or pixel format");
        // CBulanek::OnShow installs the team palette. Embedded palette chunks
        // update it in place, while other tracks retain the supplied colors.
        const palette = image.add(28).readPointer();
        teamColors(palette, 0);
        fill(palette.add(1024), 0x31, stride * height);
        const rows = height + 4, bounds = box(2, 2, width + 2, height + 2);
        allocate(target, width + 4, rows, 4, 0, -1);
        const pitch = target.add(16).readS32(), pixels = target.add(28).readPointer();
        const frames = [];
        let next = 0;
        // Play the full stream, then the frame at the loop point and a restart.
        for (let i = 0; i <= last + 2; ++i) {
            if (i === last + 2) next = 0;
            const length = source.add(header + next).readU32();
            if (length < 5 || next + header + length > size)
                throw Error("invalid frame " + i);
            next += length;
            if (i === last && header + next !== size)
                throw Error("unexpected last frame");
            if (header + next === size) next = loop;
            // Hand the open stream off to the player's cache during playback.
            if (i === (last >> 1) + 1) invoke(video, 4, "void", []);
            if (i === 0 || i === last + 2) begin(player);
            else advance(player);
            if (entry.readU32() !== next)
                throw Error("cursor differs at frame " + i);
            fill(pixels, 0x31, pitch * rows);
            blit(target, bounds, image, NULL, NULL);
            captures.write(pixels.readByteArray(pitch * rows));
            frames.push([player.add(0x38).readU32(), next, image.add(24).readU8(),
                         !image.add(32).readPointer().isNull()]);
        }
        return {id, width, height, rows, pitch, format, size, frames};
    } finally {
        for (const object of [target, video, player])
            invoke(object, 2, "void", []);
    }
}

function movie(id, source, size, captures) {
    const file = createDsm(), player = createPlayer();
    const video = checkedCast(file, 14), audio = checkedCast(file, 15);
    const target = checkedCast(createImage(), 13), handle = Memory.alloc(4);
    try {
        const header = deserialize(file, source, size);
        if (header !== 36 || source.readU32() !== size)
            throw Error("invalid DSM header");
        addTrack(player, video);
        selectTrack(player, 0, 0);
        const image = player.add(0x30).readPointer();
        const cursor = player.add(0x1c).readPointer().readPointer();
        handle.writePointer(invoke(audio, 5, "pointer", []));
        if (!cursor.equals(handle.readPointer()))
            throw Error("audio and video acquired separate cursors");
        const width = video.add(4).readS32(), height = video.add(8).readS32();
        const count = video.add(20).readU32(), audioBytes = audio.add(4).readU32();
        const rows = height + 4, bounds = box(2, 2, width + 2, height + 2);
        allocate(target, width + 4, rows, 4, 0, -1);
        const pitch = target.add(16).readS32(), pixels = target.add(28).readPointer();
        const samples = Memory.alloc(audioBytes), frames = [];
        let next = header, consumed = 0;
        for (let i = 0; i <= count; ++i) {
            if (i === count) {
                if (next !== size || consumed !== audioBytes)
                    throw Error("incomplete DSM playback");
                next = header;
            }
            // Audio reads queue the JPEGs. At an exact chunk boundary the
            // reader prefetches the next frame, including at the loop point.
            const jpegBytes = source.add(next).readU32();
            next += 4 + jpegBytes;
            if (next + 4 > size) throw Error("truncated DSM frame " + i);
            const length = source.add(next).readU32();
            next += 4;
            if (!length || next + length > size || length > audioBytes)
                throw Error("invalid DSM audio chunk " + i);
            invoke(audio, 6, "void", ["pointer", "pointer", "uint"], handle, samples, length);
            if (compare(samples, source.add(next), length))
                throw Error("PCM differs at frame " + i);
            next += length;
            consumed += length;
            if (cursor.add(0x2c).readS32() !== 2)
                throw Error("missing queued JPEG at frame " + i);
            if (i === 0) begin(player);
            else advance(player);
            if (cursor.add(0x2c).readS32() !== 1 || image.add(4).readS32() !== width ||
                    image.add(8).readS32() !== height || image.add(12).readS32() !== 5)
                throw Error("DSM decode failed at frame " + i);
            fill(pixels, 0x31, pitch * rows);
            blit(target, bounds, image, NULL, NULL);
            captures.write(pixels.readByteArray(pitch * rows));
            frames.push([player.add(0x38).readU32(), jpegBytes, length]);
        }
        return {id, width, height, rows, pitch, size, frames, audioBytes};
    } finally {
        if (!handle.readPointer().isNull())
            invoke(audio, 7, "void", ["pointer"], handle.readPointer());
        for (const object of [target, video, player])
            invoke(object, 2, "void", []);
    }
}

function roundTrip(id, type, source, size, captures, encoded) {
    const isFont = type === 54, isJpeg = type === 21;
    const owner = isFont ? createFont() : isJpeg ? createJpeg() : createImage();
    const image = checkedCast(owner, 13);
    const serial = checkedCast(owner, 6);
    const target = checkedCast(createImage(), 13);
    const output = createStream();
    init(output, size, isJpeg ? 4096 : 0);
    const writer = checkedCast(output, 7);
    try {
        if (deserialize(owner, source, size) !== size)
            throw Error(id + " did not consume the full resource");
        const width = image.add(4).readS32(), height = image.add(8).readS32();
        const format = image.add(12).readS32(), stride = image.add(16).readS32();
        const colors = image.add(52).readS32();
        const bytes = stride * height + (format < 4 ? colors * 4 : 0);
        const mask = image.add(32).readPointer();
        if (width <= 0 || height <= 0 || bytes <= 0 || (isJpeg && format !== 5))
            throw Error("invalid image dimensions or format");
        if (!isJpeg && (bytes > size - 26 ||
                compare(image.add(28).readPointer(), source.add(26), bytes) ||
                mask.isNull() !== !source.add(25).readU8() ||
                (!mask.isNull() && compare(mask, source.add(26 + bytes), width * height))))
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
        const written = invoke(writer, 7, "int64", []).toNumber();
        if (isJpeg) {
            // JPEG serialization is lossy. Compare the compressed outputs of the two games.
            const data = buffer(output);
            if (written < 4 || data.readU16() !== 0xd8ff || data.add(written - 2).readU16() !== 0xd9ff)
                throw Error("incomplete JPEG");
            encoded.write(data.readByteArray(written));
        } else if (written !== size || compare(buffer(output), source, size)) {
            throw Error(id + " differs after rendering and serialization");
        }
        return {id, isFont, isJpeg, width, height, rows, pitch, format, size, written,
                mask: !mask.isNull(), text, variants};
    } finally {
        for (const object of [writer, target, image])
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
        const encoded = new File("encoded.bin", "wb");
        const results = [];
        try {
            for (let i = 0; i < records.byteLength; ) {
                const header = input.add(i);
                const id = header.readU32(), type = header.add(4).readU32(), size = header.add(8).readU32();
                try {
                    const source = header.add(12);
                    if (type === 52) results.push(play(id, source, size, captures));
                    else if (type === 76) results.push(movie(id, source, size, captures));
                    else results.push(roundTrip(id, type, source, size, captures, encoded));
                } catch (error) {
                    throw Error("resource " + id + " failed: " + error.stack);
                }
                i += 12 + size;
            }
        } finally {
            captures.close();
            encoded.close();
        }
        send(results);
    }
});
Interceptor.flush();
