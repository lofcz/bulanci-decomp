{
const interfaces = new Map(), casts = {}, tints = {};
let step = 0, mainThread, defaults = 0, savedOffset, written, failedName;

function watch(name, fields = []) {
    const n = ++step;
    File.writeAllText("watch-" + n + ".json", JSON.stringify({name, fields, body}));
    const deadline = Date.now() + 15000;
    while (Date.now() < deadline) {
        try {
            if (File.readAllText("armed-" + n) === "ok") return;
        } catch (_) {}
        Thread.sleep(0.01);
    }
    throw Error("hardware watch handshake timed out for " + name);
}

function lifetime(name, ctor, dtor, fields) {
    let owner;
    Interceptor.attach(at(ctor), {
        onEnter() {
            if (owner || this.threadId !== mainThread) return;
            owner = this.context.ecx;
            watch(name, fields.map(([field, offset, width = 4]) => [field, owner.add(offset), width]));
        }
    });
    Interceptor.attach(at(dtor), {
        onEnter() {
            this.done = owner && this.context.ecx.equals(owner) && this.threadId === mainThread;
        },
        onLeave() {
            if (this.done) watch(name);
        }
    });
}

Interceptor.attach(at("classRegistry"), {
    onEnter(args) { interfaces.set(args[0].toUInt32(), this.context.ecx); }
});
Interceptor.attach(at("tryCast"), {
    onEnter(args) {
        const id = args[0].toUInt32();
        casts[id] = (casts[id] || 0) + 1;
    }
});
Interceptor.attach(at("palette"), {
    onEnter(args) {
        this.palette = args[0];
        this.index = args[1].toInt32();
    },
    onLeave() {
        const tint = this.palette.add(127 * 4).readU32();
        if (this.index in tints && tints[this.index] !== tint)
            throw Error("inconsistent tint for color " + this.index);
        tints[this.index] = tint;
    }
});
Interceptor.attach(at("winMain"), {
    onEnter() {
        mainThread = this.threadId;
        if (config.fields !== "registry") return;
        watch("CDSClassRegistry", [
            ["interface11.next", interfaces.get(11), 4],
            ["interface11.id", interfaces.get(11).add(4), 4],
            ["IDSImage.id", interfaces.get(13).add(4), 4],
            ["IDSAudioSource.id", interfaces.get(15).add(4), 4]
        ]);
    },
    onLeave() {
        if (config.fields === "registry") watch("CDSClassRegistry");
        send({event: "fields", casts, tints, defaults, savedOffset, written, failedName, descriptors: [...interfaces.keys()]});
    }
});

const view = ["CDSView.reservedViewState", 0x40];
switch (config.fields) {
case "app":
    lifetime("CDSApp", "gameCtor", "gameDtor",
        [view, ["reserved", 0x278], ["mouseIndex", 0x27c]]);
    break;
case "menu": {
    lifetime("CAdvertising", "advertising", "advertisingDtor",
        [view, ["splashAnimation", 0x88], ["dismissBlocked", 0x8c, 1]]);
    lifetime("CExitDlg", "exitDialog", "windowDtor",
        [view, ["centrumLogo", 0x70], ["reserved", 0x74], ["startsLeftLabel", 0x78]]);
    let start;
    Interceptor.attach(at("start"), {onEnter() { start = body; }});
    Interceptor.attach(at("menuExit"), {
        onEnter() { send({event: "menuExit", frame: frames}); }
    });
    function press(key) {
        const window = at("window").readPointer();
        deliver(window, 0x100, key, 1);
        deliver(window, 0x101, key, 0xc0000001);
    }
    finishMenu = () => press(0x0d);
    Interceptor.attach(at("body"), {
        onLeave() {
            if (body === 3) press(0x20);
            if (body === start + 6) press(0x4b);
        }
    });
    break;
}
case "actor":
    lifetime("CListViewer", "listViewer", "listViewerDtor",
        [view, ["afterItemSize", 0xa8], ["items.size", 0xb4]]);
    lifetime("CBulanek", "actorCtor", "actorDtor", [
        ["reservedPoint.x", 0x14c], ["reservedPoint.y", 0x150],
        ["reservedByte", 0x169, 1], ["previousWeaponAnchor.x", 0x154]
    ]);
    break;
case "arena":
    lifetime("CStartGame2", "lobby", "lobbyDtor", [
        view, ["levelList", 0xb4], ["duplicateSerialWarningPending", 0xbc, 1],
        ["duplicateSerialBroadcastPending", 0xbd, 1]
    ]);
    lifetime("CGaming", "world", "arenaDtor", [
        ["reservedValue", 0x30c], ["reservedText", 0x310],
        ["reservedFlag", 0x314, 1], ["insertLayer", 0x341, 1]
    ]);
    break;
case "array":
    lifetime("CGaming.reservedItems", "world", "arenaDtor",
        [["entries", 0x2e8], ["capacity", 0x2ec], ["size", 0x2f0], ["growth", 0x2f4]]);
    break;
case "layout":
    lifetime("CGaming", "world", "arenaDtor", [
        ["afterTeleportPoints", 0x308], ["beforeEntityRoot", 0x318],
        ["beforeInsertLayer", 0x340, 1], ["insertLayer", 0x341, 1]
    ]);
    break;
case "settings":
    lifetime("CBulanciConfigStore", "gameCtor", "gameDtor", [
        ["passThroughSetting.low", 0x302, 2], ["passThroughSetting.high", 0x304, 2], ["historyPage.low", 0x306, 2]
    ]);
    Interceptor.attach(at("defaults"), {onEnter() { defaults++; }});
    Interceptor.attach(at("readPastEnd"), function () {
        const {ebx, ecx, edx, esp} = this.context;
        if (esp.add(12).readPointer().equals(at("narrowReturn"))) {
            const requested = ebx.toUInt32();
            const offset = ecx.toUInt32() - requested;
            const available = edx.add(0x10).readU64().toNumber() - offset;
            failedName = {offset, requested, available};
        }
    });
    Interceptor.attach(at("saveSetting"), function () {
        const stream = this.context.ecx.add(0x18).readPointer();
        savedOffset = stream.add(0x10).readU64().toNumber();
    });
    Interceptor.attach(at("writeResult"), function () {
        const {eax, ebx, edi, esi} = this.context;
        if (esi.readUtf16String() === "Config" && eax.isNull())
            written = Checksum.compute("sha256", ebx.readByteArray(edi.toUInt32()));
    });
    break;
}
Interceptor.flush();
}
