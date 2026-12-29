function trainingSession() {
    const assign = new NativeFunction(at("assign"), "pointer", ["pointer", "pointer"], "thiscall");
    const startGame = new NativeFunction(at("startGame"), "void", ["pointer"],
        {abi: "thiscall", traps: "all"});
    const endModal = new NativeFunction(at("endModal"), "void", ["pointer", "uint"], "thiscall");
    const endRound = new NativeFunction(at("endRound"), "void", ["pointer", "uint", "uint"], "thiscall");
    const firstLevelResource = 100000, accept = 0x8002;
    const packs = new Map(), stats = {};
    let start, lobby, game, arena, level, phase, complete;

    function fail(message) {
        send({failure: (level ? level.file : "training") + ": " + message});
        recv("stop", () => {}).wait();
    }

    Interceptor.attach(at("connect"), {onEnter() { fail("unexpected DirectPlay session"); }});
    Interceptor.attach(at("handleError"), {onEnter() { fail("game exception"); }});
    Interceptor.attach(at("start"), {onEnter() { start = body; }});
    Interceptor.attach(at("lobby"), {onEnter() { lobby = body; }});
    Interceptor.attach(at("openPack"), {
        onEnter(args) { this.file = args[0].readUtf16String().split(/[/\\]/).pop(); },
        onLeave(result) {
            if (!result.isNull()) packs.set(result.toString(), this.file);
        }
    });
    Interceptor.replace(at("play"), new NativeCallback(function(app) {
        game = app.add(0x284);
        for (const entry of config.previews) {
            level = entry;
            const before = frames;
            assign(game.add(0xcc), Memory.allocUtf16String(level.guid));
            Object.assign(stats, {file: level.file, key: level.key, resources: [], source: "", music: null});
            send({event: "select", file: level.file, frame: frames});
            startGame(game);
            if (arena || frames !== before + 2) fail("incomplete round");
        }
        deliver(at("window").readPointer(), 0x10, 0, 0);
        return 0;
    }, "uint8", ["pointer"], "thiscall"));
    Interceptor.attach(at("world"), {
        onEnter(args) {
            if (!level || !game.equals(args[0])) fail("invalid arena owner");
            arena = this.context.ecx;
            send({event: "world", tick, body, renders, locks, seed: game.add(0xd4).readU32(), frame: frames});
        }
    });
    Interceptor.attach(at("lookup"), {
        onLeave(row) {
            if (!arena) return;
            if (row.isNull()) fail("level missing");
            const filename = packs.get(row.add(12).readPointer().toString());
            if (filename !== level.file || row.readU32() !== level.key) fail("wrong provider " + filename);
            stats.source = filename;
        }
    });
    Interceptor.attach(at("getResource"), {
        onEnter(args) {
            if (!arena) return;
            const key = args[0].toUInt32();
            if (key < firstLevelResource) return;
            if (key !== level.key && !level.graphics.includes(key)) fail("unexpected resource " + key);
            stats.resources.push(key);
        }
    });
    Interceptor.attach(at("setSound"), {
        onEnter(args) {
            stats.music = args[0].toUInt32();
            if (!arena || stats.music !== level.music || args[1].toUInt32()) fail("unexpected audio binding");
            args[0] = ptr(0);
        }
    });
    Interceptor.attach(at("constructCounter"), {
        onLeave() {
            if (stats.music === null || !stats.source) fail("script did not initialize");
            phase = "loading";
        }
    });
    Interceptor.attach(at("loadMusic"), {
        onEnter() {
            if (phase || stats.scene !== "loading") fail("loading image missed");
        }
    });
    Interceptor.attach(at("showArena"), {
        onLeave() {
            if (arena && stats.scene === "loading") phase = "arena";
        }
    });
    Interceptor.attach(at("destroyArena"), {
        onEnter() {
            if (!arena || !arena.equals(this.context.ecx)) fail("wrong arena released");
            send({event: "end", frame: frames});
            arena = null;
            phase = null;
        }
    });

    function advance() {
        if (!start) return;
        const window = at("window").readPointer();
        if (!level) {
            selectTraining(window, start, lobby);
        } else if (complete) {
            complete = false;
            endRound(game, 0, accept);
            endModal(arena, accept);
            deliver(window, 0x200, 0, (512 << 16) | 300);
        }
    }

    function ready() {
        if (!phase) return false;
        stats.scene = phase;
        complete = phase === "arena";
        phase = null;
        return true;
    }

    return {stats, advance, ready};
}
