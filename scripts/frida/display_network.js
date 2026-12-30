// The display harness invokes advance() on the game's UI thread between frames.
function trainingSession() {
    const processPacket = new NativeFunction(at("receivePacket"), "void",
        ["pointer", "uint", "pointer", "uint"],
        {abi: "thiscall", traps: "all"});
    let start, lobby, game, world, firstPoll, closed;
    let levels, response;
    const peer = Memory.alloc(4);
    const stats = {primary: 0, bullet: 0, player: 0, bounds: [], stage: "setup"};
    const short = n => [n & 255, (n >>> 8) & 255];
    const word = n => [...short(n), ...short(n >>> 16)];
    const wide = text => [...text, "\0"].flatMap(c => short(c.charCodeAt(0)));
    const bytes = (p, n) => Array.from(new Uint8Array(p.readByteArray(n)));

    function packet(data, sender = 2) {
        const message = Memory.alloc(data.length);
        message.writeByteArray(data);
        try {
            processPacket(game, sender, message, data.length);
        } catch (e) {
            throw Error("command " + data[0] + " failed: " + e + " " + JSON.stringify(e.context));
        }
        send({event: "packet", code: data[0], size: data.length, sender,
              phase: game.add(0x30).readU8()});
    }

    for (const name of ["connect", "joinTcp"]) {
        Interceptor.attach(at(name), {onEnter() {
            send({failure: "offline replay attempted DirectPlay connection"});
            recv("stop", () => {}).wait();
        }});
    }
    Interceptor.replace(at("transmit"), new NativeCallback((owner, target, data, size, flags) => {
        if (!owner.equals(peer) || target || flags !== 1)
            throw Error("unexpected outgoing peer packet");
        if (level && data.readU8() === 21) return level.transmit(data, size);
        if (data.readU8() !== 1) throw Error("expected roster");
        response = bytes(data, size);
    }, "void", ["pointer", "uint", "pointer", "uint", "uint"], "thiscall"));

    Interceptor.attach(at("bindings"), {onEnter() {
        game = this.context.ecx;
        send({event: "loading"});
        recv("joined", () => {}).wait();
    }});
    function joinSession() {
        const provider = providerField();
        if (!provider.readPointer().isNull() || game.add(0xd8).readU8() !== 1)
            throw Error("expected an offline single-player game");
        const names = game.add(0xbc).readPointer();
        const count = game.add(0xc4).readS32();
        levels = Array.from({length: count}, (_, i) => {
            const name = names.add(i * 4).readPointer().readUtf16String();
            const encoded = Memory.allocAnsiString(name);
            return bytes(encoded, encoded.readCString().length);
        });
        if (!levels.length || levels.some(level => level.length > 36))
            throw Error("unexpected level catalog " + JSON.stringify(levels.map(v => v.length)));
        // Supply the same transport-assigned IDs and slot counts a host sees
        // while waiting for one peer. The message handler owns all transitions.
        game.add(0x30).writeU8(2);
        game.add(0x31).writeU32(1);
        game.add(0x168).writeU32(1);
        game.add(0xe2).writePointer(game.add(0x168));
        game.add(0xd8).writeU8(2);
        game.add(0xd9).writeU8(1);
        function join(players, available, error) {
            response = null;
            const names = available.flatMap(name => name.concat(Array(36 - name.length).fill(0)));
            packet([0, game.add(0x35).readU8(), players, ...word(available.length),
                    ...Array(35).fill(0), ...names]);
            if (!response || response[5] !== 2 || response[15] !== (error || 2) ||
                    response[11] !== (error ? 0 : 1))
                throw Error("unexpected join response " + JSON.stringify(response));
            send({event: "roster", count: response[6], keys: [response[11], response[15]],
                  levels: response[31], size: response.length});
        }
        provider.writePointer(peer);
        try {
            join(2, [], 1);
            join(1, [], 2);
            join(1, levels, 0);
        } finally {
            provider.writePointer(ptr(0));
        }
        packet(response, 1);
        initializeQueue(queue(), 2 * QueueGrowth, QueueGrowth);
        if (game.add(0xd9).readU8() !== 2 || game.add(0xda).readU8() !== 2 ||
                game.add(0x175).readU32() !== 2 || game.add(0xc4).readS32() !== count)
            throw Error("invalid joined player slots");
    }

    const QueueGrowth = 4096;
    const BufferTooSmall = 0x8877001e;
    const queue = () => game.add(0x1b0);
    const providerField = () => game.add(0x1dc);
    const level = config.steelWorks ? steelWorks(() => game, providerField, peer, packet, bytes) : null;
    const initializeQueue = new NativeFunction(at("initQueue"), "void",
        ["pointer", "int", "int"], "thiscall");
    const tickNetwork = new NativeFunction(at("gameTimer"), "void", ["pointer", "uint"],
        {abi: "thiscall", traps: "all"});

    function reportQueue(phase, data) {
        const stream = queue();
        const length = stream.add(0x18).readU32();
        if (length > stream.add(0x1c).readU32()) throw Error("invalid pause buffer length");
        send({event: "pauseBuffer", phase, data, position: stream.add(0x14).readU32(),
              contents: length ? bytes(stream.add(0x28).readPointer(), length) : [],
              remoteInput: stats.remoteInput, seconds: game.add(0x20e).readU16()});
    }
    for (const phase of ["beginBuffer", "finishBuffer"]) {
        Interceptor.attach(at(phase), {
            onEnter() {
                if (!game.equals(this.context.ecx) || !providerField().readPointer().isNull())
                    throw Error("expected an offline pause");
                reportQueue("before-" + phase);
                providerField().writePointer(peer);
            },
            onLeave() {
                providerField().writePointer(ptr(0));
                reportQueue("after-" + phase);
            }
        });
    }

    let pending;
    Interceptor.replace(at("receive"), new NativeCallback((owner, sender, buffer, length) => {
        if (!owner.equals(peer) || !pending) throw Error("unexpected receive");
        const capacity = length.readU32();
        length.writeU32(pending.length);
        if (capacity < pending.length) return BufferTooSmall;
        sender.writeU32(2);
        buffer.writeByteArray(pending);
        pending = null;
        return 0;
    }, "int", ["pointer", "pointer", "pointer", "pointer"], "thiscall"));

    function peerPacket(data) {
        if (!game.add(0x20d).readU8()) return packet(data);
        if (!providerField().readPointer().isNull()) throw Error("unexpected peer");
        providerField().writePointer(peer);
        pending = data;
        try {
            tickNetwork(game.add(4), 0);
            if (pending) throw Error("missing receive");
            reportQueue("receive", data);
            send({event: "packet", code: data[0], size: data.length, sender: 2,
                  phase: game.add(0x30).readU8()});
        } finally {
            providerField().writePointer(ptr(0));
        }
    }
    rpc.exports = {join: joinSession, packet: peerPacket};
    if (level) rpc.exports.action = level.action;

    for (const stage of ["start", "lobby", "world"]) {
        Interceptor.attach(at(stage), {onEnter() {
            if (stage === "start") start = body;
            if (stage === "lobby") {
                lobby = body;
                providerField().writePointer(peer);
            }
            if (stage === "world") world = body;
            send({event: stage, body, tick, renders, locks});
        }, onLeave() {
            if (stage === "lobby") providerField().writePointer(ptr(0));
        }});
    }
    Interceptor.attach(at("poll"), {onEnter() {
        if (!firstPoll) firstPoll = body;
    }});
    for (const key of ["primary", "bullet", "remoteInput", "remoteFire", "remoteReload",
                       "placePickup", "remotePickup", "remoteSpecial", "remoteHit", "remoteRespawn"]) {
        stats[key] = 0;
        Interceptor.attach(at(key), {onEnter() { stats[key]++; }});
    }
    Interceptor.attach(at("player"), {onEnter() {
        const actor = this.context.ecx;
        if (actor.add(0x70).readU8() !== 1) return;
        stats.player++;
        stats.bounds = [0x20, 0x24, 0x28, 0x2c].map(offset => actor.add(offset).readS32());
    }});

    function click(window, elapsed, x, y) {
        const point = (y << 16) | x;
        if (!elapsed) deliver(window, 0x200, 0, point);
        if (elapsed === 10) deliver(window, 0x201, 1, point);
        if (elapsed === 20) deliver(window, 0x202, 0, point);
    }
    function setup(elapsed) {
        if (elapsed === 40) {
            packet([2, 1, ...wide("Peer")]);
            packet([3, 1, 3]);
            stats.stage = "peer";
        }
        if (elapsed === 55) {
            packet([4, 1, ...word(120)]);
            packet([100, 1]);
            packet([5, ...levels[levels.length - 1], 0]);
            stats.stage = "settings";
        }
        if (elapsed === 70) {
            packet([6, 1, ...wide("Ready")]);
            packet([7, 3]);
            packet([8, 1, 1]);
            packet([9, 0, ...word(0)]);
            stats.stage = "chat";
        }
        if (elapsed === 85) {
            const selected = level ? levels.find(id => String.fromCharCode(...id) === level.guid) : levels[0];
            if (!selected) throw Error("missing level GUID");
            packet([5, ...selected, 0]);
            // Exercise the state guards before the arena exists.
            for (let command = 10; command <= 25; ++command)
                packet([command, 1, 0, 0, 0, 0, 0, 0]);
            packet([...word(5), ...word(0), ...word(99)], 0);
            stats.stage = "ready";
        }
    }
    function play(elapsed) {
        function packet(data) {
            send({event: "deliver", data});
            recv("delivered", () => {}).wait();
        }
        const position = (x, y) => [...short(x), ...short(y)];
        if (elapsed === 4) {
            stats.stage = "game";
            packet([12, 1, 1]);
            packet([13, 1, 1, ...position(370, 255)]);
        }
        if (elapsed === 14) packet([13, 1, 5, ...position(420, 255)]);
        if (elapsed === 18) packet([13, 1, 9, ...position(420, 255)]);
        if (elapsed === 24) packet([14, 1]);
        if (elapsed === 34) packet([17, 1]);
        if (elapsed === 39) packet([18, ...short(99)]);
        if (elapsed === 44) packet([19, ...position(260, 320)]);
        if (elapsed === 51) packet([20, 1]);
        if (elapsed === 60) packet([24, 1, 101, ...position(540, 380)]);
        if (elapsed === 67) packet([25, 101, 1, 1]);
        if (elapsed === 74) packet([22, 0, 1]);
        if (elapsed === 84) packet([23, 0, 1]);
        if (elapsed === 94) {
            packet([10, 1, 1]);
            stats.stage = "paused";
        }
        if (elapsed === 100) packet([13, 1, 1, ...position(310, 255)]);
        if (elapsed === 104) packet([18, ...short(97)]);
        if (elapsed === 108) {
            packet([10, 1, 0]);
            stats.stage = "resumed";
        }
        if (elapsed === 127) {
            packet([15, 1, 0, 1, ...position(420, 255)]);
            stats.stage = "hit";
        }
        if (elapsed === 168) {
            packet([16, 1, 2, ...position(490, 340)]);
            stats.stage = "respawned";
        }
    }
    function advance() {
        if (!start) return;
        const window = at("window").readPointer();
        if (!lobby) {
            click(window, body - start - 75, 287, 198);
            click(window, body - start - 142, 304, 529);
        } else if (!world) {
            setup(body - lobby);
            click(window, body - lobby - 108, 304, 529);
        } else if (firstPoll) {
            if (level) level.advance(body - firstPoll);
            else play(body - firstPoll);
        }
        if (frames === config.frames && !closed) {
            closed = true;
            deliver(window, 0x10, 0, 0);
        }
        if (body - start > 2400 && !closed) throw Error("network replay did not finish");
    }
    function ready() {
        if (!world) return lobby && [35, 50, 65, 80, 95].includes(body - lobby);
        return firstPoll && stats.player;
    }
    return {stats, advance, ready};
}
