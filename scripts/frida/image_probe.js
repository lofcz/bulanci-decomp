"use strict";

if (Process.arch !== "ia32") throw Error("expected the x86 game");
const base = Process.mainModule.base;
const library = Module.load(dllPath);
const sites = JSON.parse(File.readAllText("sites.json"));
const at = va => {
    if (!sites) return base.add(va - 0x400000);
    if (!(va in sites)) throw Error("unmapped game address 0x" + va.toString(16));
    return base.add(sites[va]);
};

// Keep the table alive throughout the replay. On the reference build the
// adapter still uses the original PE addresses directly.
const bindings = sites && Memory.alloc(8 * (Object.keys(sites).length + 1));
if (bindings) {
    let cursor = bindings;
    for (const va of Object.keys(sites)) {
        cursor.writeU32(Number(va));
        cursor.add(4).writePointer(at(Number(va)));
        cursor = cursor.add(8);
    }
    cursor.writeU32(0);
    const map = new NativeFunction(library.getExportByName("MapGameSites"), "void",
        ["pointer", "pointer"], {traps: "none"});
    map(base, bindings);
}

// Show complete RGB565 pages through the game's windowed DirectDraw path.
// Each page stays on screen until the host has verified the X desktop.
function presentPages(pages, done) {
    if (!pages.length) throw Error("missing image pages");
    const invalidate = new NativeFunction(at(0x42bd70), "void",
        ["pointer", "pointer", "int"], {abi: "thiscall", traps: "none"});
    let index = 0, pending = null;
    const unlock = Interceptor.attach(at(0x429930), {onEnter() {
        if (pending || !this.returnAddress.equals(at(0x42bc00).add(0x10a))) return;
        const surface = this.context.ecx, app = surface.sub(0x7c), page = pages[index];
        if (!app.add(0xe4).readU8()) throw Error("enable Windowed as described in trace_leaf.sh");
        for (const image of [surface.add(4), page]) {
            const fields = [4, 8, 12, 16].map(i => image.add(i).readS32());
            if ([800, 600, 4, 1600].some((v, i) => fields[i] !== v))
                throw Error("expected 800x600 RGB565, got " + fields);
        }
        invalidate(app, NULL, 1);
        const pixels = surface.add(32).readPointer();
        Memory.copy(pixels, page.add(28).readPointer(), 960000);
        pending = {app, pixels: pixels.readByteArray(960000)};
    }});
    const result = Interceptor.attach(at(0x42a550), {onEnter(args) {
        if (!pending || !this.returnAddress.equals(at(0x42bae0).add(0x80))) return;
        const {app, pixels} = pending;
        if (!this.context.ecx.equals(app) || args[0].toInt32() < 0) throw Error("presentation failed");
        send({presented: true, x: app.add(0xcc).readS32(), y: app.add(0xd0).readS32(),
              frame: ++index}, pixels);
        recv("captured", () => {}).wait();
        pending = null;
        if (index === pages.length) {
            unlock.detach();
            result.detach();
            done();
        }
    }});
    Interceptor.flush();
}
