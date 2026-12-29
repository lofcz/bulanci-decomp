{
const providers = new Map(), indices = new Map(), painted = new Map();
const opened = [], added = [], levels = [];
const text = p => p.isNull() ? "" : p.readUtf16String();

Interceptor.attach(at("openPack"), {
    onEnter(args) {
        this.file = text(args[0]).split(/[/\\]/).pop();
    },
    onLeave(result) {
        opened.push({file: this.file, accepted: !result.isNull()});
        if (!result.isNull()) providers.set(result.toString(), this.file);
    }
});
Interceptor.attach(at("levelTable"), {
    onEnter() { this.table = this.context.ecx.add(0x35); },
    onLeave() {
        const entries = this.table.readPointer(), count = this.table.add(8).readU32();
        for (let i = 0; i < count; ++i) {
            const row = entries.add(i * 4).readPointer();
            indices.set(row.toString(), i);
            levels.push({file: providers.get(row.add(12).readPointer().toString()),
                         key: row.readU32(), version: row.add(4).readS32(),
                         title: text(row.add(8).readPointer()), guid: text(row.add(16).readPointer())});
        }
        send({event: "catalog", opened, levels});
    }
});
Interceptor.attach(at("addLevel"), {
    onEnter(args) { added.push(indices.get(args[0].toString())); }
});
Interceptor.attach(at("renderLevel"), {
    onEnter(args) {
        const index = args[1].add(4).readS32();
        const source = indices.get(args[1].add(8).readPointer().toString());
        const title = text(args[1].add(16).readPointer());
        if (source !== added[index] || title !== levels[source].title)
            throw Error("wrong level at lobby row " + index);
        const top = args[0].add(4).readS32(), bottom = args[0].add(12).readS32();
        if (!painted.has(index) && top >= 323 && bottom <= 475)
            painted.set(index, {frame: frames + 1, top, bottom});
    }
});
Interceptor.attach(at("menuDtor"), {
    onEnter() { send({event: "lobby", added, painted: Array.from(painted)}); }
});
Interceptor.flush();
}
