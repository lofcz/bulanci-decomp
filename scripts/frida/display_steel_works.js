function steelWorks(game, provider, peer, packet, bytes) {
    const resolveHit = new NativeFunction(at("remoteHit"), "void",
        ["pointer", "uchar", "uchar", "uchar", "pointer", "uchar"],
        {abi: "thiscall", traps: "all"});
    let arena, stream, payload, sentAt, receiving = false, delivered = false;
    const shots = new Map();
    const point = Memory.alloc(8);
    point.writeS32(150);
    point.add(4).writeS32(23);
    const guid = "C48AEB13-1BE6-41e1-A50E-7BBA39E43188";

    Interceptor.attach(at("world"), {
        onEnter() {
            if (game().add(0xcc).readPointer().readUtf16String() !== guid)
                throw Error("wrong script selected");
            arena = this.context.ecx;
        }
    });
    for (const name of ["isNet", "sendScript"]) {
        Interceptor.attach(at(name), {
            onEnter() {
                if (!provider().readPointer().isNull()) throw Error("unexpected network provider");
                provider().writePointer(peer);
            },
            onLeave() { provider().writePointer(ptr(0)); }
        });
    }
    Interceptor.attach(at("commStream"), {
        onEnter(args) {
            stream = args[0];
            if (!game().equals(this.context.ecx) || stream.isNull())
                throw Error("missing script stream");
        },
        onLeave() {
            if (!game().add(0x1ac).readPointer().equals(stream))
                throw Error("did not retain the level stream");
            send({event: "scriptStream"});
        }
    });
    Interceptor.attach(at("receiveScript"), {onEnter(args) {
        if (!receiving || !arena.equals(this.context.ecx) || !args[0].equals(stream))
            throw Error("script received the wrong stream");
        send({event: "scriptReceive", tick});
    }});
    Interceptor.attach(at("hitScript"), {onEnter(args) {
        send({event: "scriptHit", tick, hit: [0, 1, 2].map(i => args[i].toUInt32() & 255)});
    }});
    Interceptor.attach(at("scriptBullet"), {onEnter(args) {
        send({event: "scriptShot", tick, receiving,
              origin: [args[0].readS32(), args[0].add(4).readS32()],
              action: [1, 2, 3].map(i => args[i].toUInt32() & 255)});
    }});
    Interceptor.attach(at("shot"), {onEnter() {
        shots.set(this.context.ecx.toString(), receiving);
    }});
    Interceptor.attach(at("bullet"), {onEnter() {
        const shot = this.context.ecx;
        const id = shot.toString();
        if (shots.has(id))
            send({event: "shotDraw", receiving: shots.get(id), frame: frames + 1,
                  rect: [0x30, 0x34, 0x38, 0x3c].map(offset => shot.add(offset).readS32())});
    }});

    function transmit(data, size) {
        if (receiving || payload) throw Error("repeated level transmission");
        payload = bytes(data, size);
        sentAt = tick;
        send({event: "scriptSend", tick, data: payload});
    }
    function action(name) {
        if (name === "hit") {
            resolveHit(arena, 10, 1, 2, point, 1);
            return;
        }
        if (name !== "receive" || !payload || delivered)
            throw Error("unexpected level action");
        const local = game().add(0x36);
        if (local.readU8()) throw Error("expected the host");
        receiving = true;
        local.writeU8(1);
        try {
            packet(payload, 1);
            delivered = true;
        } finally {
            local.writeU8(0);
            receiving = false;
        }
    }
    function advance(elapsed) {
        if (elapsed === 8)
            send({event: "levelAction", name: "hit"});
        else if (payload && !delivered && tick - sentAt >= 960)
            send({event: "levelAction", name: "receive"});
        else return;
        recv("acted", () => {}).wait();
    }
    return {guid, transmit, advance, action};
}
