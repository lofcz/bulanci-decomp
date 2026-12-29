"use strict";
(function () {
    "use strict";

    console.error("[+] bulanci_audio_logger.js loaded");

    const IMAGE_BASE_PE = 0x00400000;

    function findGameModule() {
        const names = [
            "bulanci_insturmented.exe", "Bulanci_insturmented.exe",
            "bulanci.exe", "Bulanci.exe", "BULANCI.EXE",
        ];
        for (const n of names) {
            try {
                const m = Process.getModuleByName(n);
                if (m) return m;
            } catch (e) {}
        }
        for (const m of Process.enumerateModules()) {
            if (m.name.toLowerCase().indexOf("bulanci") !== -1) return m;
        }
        return null;
    }

    const MOD = findGameModule();
    if (!MOD) {
        console.error("[-] Could not locate Bulanci module - aborting");
        throw new Error("Bulanci module not found");
    }
    const MODULE_BASE = MOD.base;
    const SLIDE = MODULE_BASE.sub(IMAGE_BASE_PE);
    function abs(va) { return ptr(va).add(SLIDE); }
    function hex(p)  { try { return ptr(p).toString(); } catch (e) { return String(p); } }
    function safe(fn, fb) { try { return fn(); } catch (e) { return fb; } }
    function rS32(p, o) { return safe(() => ptr(p).add(o).readS32(), null); }
    function rU32(p, o) { return safe(() => ptr(p).add(o).readU32(), null); }
    function rU8(p, o)  { return safe(() => ptr(p).add(o).readU8(),  null); }
    function rPtr(p, o) { return safe(() => ptr(p).add(o).readPointer(), null); }

    const ADDR = {
        TeleportTo:               abs(0x0041db00),
        GetAttackerQuipSlot:      abs(0x004166b0),
        ShotResolveHit:           abs(0x0041dd70),
        CreateSamplePlayer:       abs(0x00422430),
        BankDeserialize:          abs(0x00429600),
        SetMusicAndSoundBank:     abs(0x0041ba60),
        CBulanekCtor:             abs(0x0041e4b0),
        _srand:                   abs(0x004477df),
        CBulanci_OnCreate:        abs(0x00402b20),
        CGaming_ctor:             abs(0x0041ff90),
        OpenNetworkSession:       abs(0x00414dd0),
        StartGame:                abs(0x00413ce0),
        elapsedMilliseconds:      abs(0x004b3bd8),
        dsApp:                    abs(0x004b3b88),
        effectsBank:              abs(0x004b3730),
        actorVtable:              abs(0x00481e54),
    };

    console.error(`[+] module=${MOD.name} base=${MODULE_BASE} slide=${SLIDE.toInt32()}`);
    for (const k of Object.keys(ADDR)) {
        console.error(`[+]   ${k.padEnd(28)} @ ${ADDR[k]}`);
    }

    const DEFAULT_BANK = 0x10004;
    const WEAPON_BANK = 0x10003;
    const KNOWN_BANKS = {};
    function registerBank(index, source, name) {
        const bank = {
            index, source, name,
            file: "res_" + String(source).padStart(10, "0") + "_43_AudioBank.wav",
            wavDir: "extracted_all_samples/bank_" + source,
        };
        KNOWN_BANKS[index] = KNOWN_BANKS[source] = bank;
    }
    registerBank(0x10000, 65870, "bank_8bit");
    registerBank(0x10001, 65871, "bank_bedtime");
    registerBank(0x10002, 65872, "bank_steel");
    registerBank(WEAPON_BANK, 65873, "weapons");
    registerBank(DEFAULT_BANK, 65874, "default_ingame");

    const SLOT_LABEL = [
        "MENU_HOVER",
        "PLAYER1_SPAWN", "PLAYER1_ATTACKER", "PLAYER1_VICTIM",
        "PLAYER2_SPAWN", "PLAYER2_ATTACKER", "PLAYER2_VICTIM",
        "PLAYER3_SPAWN", "PLAYER3_ATTACKER", "PLAYER3_VICTIM",
        "PLAYER4_SPAWN", "PLAYER4_ATTACKER", "PLAYER4_VICTIM",
        "SHOTGUN_FIRE", "RADIO_PRESS", "SHOTGUN_PICKUP", "RELOAD", "START_STOP",
        "COUNTDOWN", "PISTOL_EMPTY", "ICON_CLICK", "PISTOL_FIRE", "SHOTGUN_DEATH", "DEATH",
        "MENU_HISTORY", "MENU_EXIT", "MENU_QUIT", "MENU_START", "MENU_PLAY",
        "SCORE", "VOLUME_PREVIEW", "TIME_BONUS", "INVISIBILITY", "AMMO", "OPPONENT_BONUS",
        "SHIELD", "TELEPORT", "HELP", "VAMPIRE_SPAWN", "VAMPIRE_ATTACKER", "VAMPIRE_VICTIM",
    ];
    const WEAPON_SLOT_LABEL = [
        "MINE_PICKUP", "EXPLOSION", "MACHINE_GUN_PICKUP", "MACHINE_GUN_FIRE",
        "MACHINE_GUN_END", "ROCKET_PICKUP", null, "ROCKET_FIRE",
    ];

    const ATTACKER_QUIP_TABLE = abs(0x004aef88);
    function attackerQuipTable() {
        const slots = {};
        for (let i = 0; i < 4; ++i)
            slots[i] = rU32(ATTACKER_QUIP_TABLE, i * 4);
        return slots;
    }

    const playerScores = new Map();
    function fmtDelta(n) { return (n >= 0 ? "+" : "") + n; }
    function snapshotPlayer(bulanekPtr) {
        if (!bulanekPtr) return null;
        const x = ptr(bulanekPtr);
        if (x.isNull()) return null;
        try {
            return {
                ptr:        x.toString(),
                slot:       rU8(x, 0x70),
                bSlotKind:  rU8(x, 0x124),
                bTeamColor: rU8(x, 0x123),
                kills:      rS32(x, 0x128),
                deaths:     rS32(x, 0x13c),
                lives:      rS32(x, 0x18c),
            };
        } catch (e) { return null; }
    }
    function maybeEmitScore(p) {
        if (!p) return;
        const key   = p.ptr;
        const prev  = playerScores.get(key);
        const score = p.kills - p.deaths;
        if (prev &&
            prev.kills === p.kills &&
            prev.deaths === p.deaths &&
            prev.lives  === p.lives) {
            return;
        }
        const isNew = !prev;
        const delta = prev ? {
            dKills:  p.kills  - prev.kills,
            dDeaths: p.deaths - prev.deaths,
            dLives:  p.lives  - prev.lives,
            dScore:  score - (prev.kills - prev.deaths),
        } : null;
        playerScores.set(key, { ...p, score });

        emit("score", {
            ptr:            p.ptr,
            slot:           p.slot,
            quipIndex:      p.bSlotKind,
            hitsRemaining:  p.lives,
            bSlotKind:      p.bSlotKind,
            bTeamColor:     p.bTeamColor,
            kills:          p.kills,
            deaths:         p.deaths,
            score:          score,
            nLivesRemaining: p.lives,
            isNew:          isNew,
            change:         delta,
            livesNote:      "Hits remaining before death for roaming opponents",
        });

        const YEL = "\x1b[33m";
        const DIM = "\x1b[2m";
        const RST = "\x1b[0m";
        const team = (p.bTeamColor === 0) ? "" : (DIM + "team=" + p.bTeamColor + RST + " ");
        const dStr = delta
            ? ` ${DIM}(Δk=${fmtDelta(delta.dKills)} Δd=${fmtDelta(delta.dDeaths)} Δl=${fmtDelta(delta.dLives)} Δs=${fmtDelta(delta.dScore)})${RST}`
            : "";
        console.log(
            `${YEL}[SCORE] P${p.slot} ${team}@ ${p.ptr} : ` +
            `score=${score}  (${p.kills}k / ${p.deaths}d)  hits=${p.lives}${dStr}${RST}`
        );
    }
    function dumpPlayerScores() {
        const out = [];
        for (const [k, v] of playerScores.entries()) {
            out.push({
                ptr: k, bSlotKind: v.bSlotKind,
                kills: v.kills, deaths: v.deaths, lives: v.lives,
                score: (v.kills|0) - (v.deaths|0),
            });
        }
        return out;
    }

    let nLivesOverride = null;
    let nLivesOverrideSlot = null;
    const nLivesTrace = { total: 0, overridden: 0, bySlot: Object.create(null) };

    function gameMode(id, inputDefault, radioAddr, inputAddr, descAddr) {
        return {
            id, inputDefault, radioAddr, inputAddr, descAddr,
            radio: MODULE_BASE.add(radioAddr).readUtf16String(),
            input: MODULE_BASE.add(inputAddr).readUtf16String(),
            desc: MODULE_BASE.add(descAddr).readUtf16String(),
        };
    }

    function slotName(bankId, slot) {
        const labels = bankId === DEFAULT_BANK ? SLOT_LABEL : bankId === WEAPON_BANK ? WEAPON_SLOT_LABEL : [];
        return labels[slot] || "BANK_SLOT_" + slot;
    }
    function wavForSlot(bankId, slot) {
        const bank = KNOWN_BANKS[bankId];
        if (!bank) return null;
        return `${bank.wavDir}/sample_${String(slot).padStart(2, "0")}.wav`;
    }

    const bankPtrToId = new Map();
    let lastBigBankPtr = null;
    function resolveDefaultBankPtr() {
        const app = rPtr(ADDR.dsApp, 0);
        return app && !app.isNull() ? rPtr(app, 0x4c0) : null;
    }

    function bankIdHint(bankPtr) {
        if (!bankPtr || bankPtr.isNull()) return null;
        const effects = rPtr(ADDR.effectsBank, 0);
        if (effects && bankPtr.equals(effects)) return WEAPON_BANK;
        const appBank = resolveDefaultBankPtr();
        if (appBank && bankPtr.equals(appBank)) return DEFAULT_BANK;
        return bankPtrToId.get(bankPtr.toString()) || null;
    }

    function dumpCompact(x) {
        const p = snapshotPlayer(x);
        if (!p) return null;
        const teleporting = rU8(x, 0x16a);
        const death = rPtr(x, 0xfc);
        return {
            ptr:                 p.ptr,
            slot:                p.slot,
            quipIndex:           p.bSlotKind,
            bSlotKind:           p.bSlotKind,
            hitsRemaining:       p.lives,
            nLivesRemaining:     p.lives,
            bTeamColor:          p.bTeamColor,
            dwScriptKillScore:   p.kills,
            dwDeathCount:        p.deaths,
            teleporting:         teleporting,
            bHitStun:            teleporting,
            alive:               death ? death.isNull() : null,
        };
    }

    let seq = 0;
    function nowMs() { try { return ADDR.elapsedMilliseconds.readU32(); } catch (e) { return null; } }
    function emit(ev, payload) {
        seq += 1;
        const rec = { n: seq, t: nowMs(), ev };
        if (payload) for (const k of Object.keys(payload)) rec[k] = payload[k];
        try {
            console.log(JSON.stringify(rec));
        } catch (e) {
            console.log(JSON.stringify({ n: seq, t: nowMs(), ev, _serialise_err: String(e) }));
        }
    }

    {
        Interceptor.attach(ADDR.SetMusicAndSoundBank, {
            onEnter(args) {
                try {
                    this.this_   = ptr(this.context.ecx);
                    this.mp3Res  = args[0].toInt32();
                    this.bankRes = args[1].toInt32();
                    this.prevPtr = rPtr(this.this_, 0x80);
                } catch (e) {
                    this.this_ = null;
                }
            },
            onLeave(retval) {
                try {
                    const newPtr = rPtr(this.this_, 0x80);
                    if (newPtr && !newPtr.isNull() && this.bankRes)
                        bankPtrToId.set(newPtr.toString(), this.bankRes);
                    const activeId = bankIdHint(newPtr);
                    const bank = KNOWN_BANKS[activeId];
                    emit("SetMusicAndSound", {
                        mp3Res:       this.mp3Res,
                        bankIndexRes: this.bankRes,
                        bankId:       this.bankRes,
                        activeBankId: activeId,
                        sourceId:     bank ? bank.source : null,
                        bankName:     bank ? bank.name : null,
                        bankFile:     bank ? bank.file : null,
                        bankPtr:      hex(newPtr),
                        prevBankPtr:  hex(this.prevPtr),
                    });
                } catch (e) {
                    emit("SetMusicAndSound", { err: String(e) });
                }
            },
        });
    }

    {
        Interceptor.attach(ADDR.BankDeserialize, {
            onEnter(args) {
                try {
                    this.facet   = ptr(this.context.ecx);
                    this.bank    = this.facet.sub(0x14);
                    this.streamableVtable = rPtr(this.facet, 0);
                } catch (e) { this.bank = null; }
            },
            onLeave(retval) {
                try {
                    if (!this.bank) return;
                    const slotVecBase = ptr(this.bank).add(0x18);
                    const pSlots    = rPtr(slotVecBase, 0x00);
                    const capacity  = rU32(slotVecBase, 0x04);
                    bankPtrToId.delete(this.bank.toString());
                    if (capacity === SLOT_LABEL.length) {
                        lastBigBankPtr = this.bank;
                        bankPtrToId.set(this.bank.toString(), DEFAULT_BANK);
                    } else if (lastBigBankPtr && this.bank.equals(lastBigBankPtr)) {
                        lastBigBankPtr = null;
                    }
                    emit("Bank_Deserialize", {
                        bankPtr:    hex(this.bank),
                        facetPtr:   hex(this.facet),
                        parentRef:  hex(this.streamableVtable),
                        streamableVtable: hex(this.streamableVtable),
                        slotCount:  capacity,
                        pSlots:     hex(pSlots),
                        capacity:   capacity,
                    });
                } catch (e) {
                    emit("Bank_Deserialize", { err: String(e) });
                }
            },
        });
    }

    {
        Interceptor.attach(ADDR.CreateSamplePlayer, {
            onEnter(args) {
                try {
                    const channel = args[0].toInt32();
                    const bank = args[1];
                    const slot = args[2].toInt32();
                    const pan = args[3].toInt32();
                    const receiver = hex(args[4]);
                    const staticFlag = args[5].toInt32();
                    let effectiveBank = bank;
                    let resolvedVia = "as-passed";
                    if (bank.isNull()) {
                        const live = resolveDefaultBankPtr();
                        if (live && !live.isNull()) {
                            effectiveBank = live;
                            resolvedVia = "g_pApp+0x4c0";
                        } else if (lastBigBankPtr) {
                            effectiveBank = lastBigBankPtr;
                            resolvedVia = "lastBigBankFallback";
                        }
                    }
                    const bankId = bank.isNull() ? DEFAULT_BANK : bankIdHint(bank);
                    const meta = KNOWN_BANKS[bankId];
                    emit("TriggerBankSample", {
                        channel:     channel,
                        category:    channel,
                        bankPtr:     hex(bank),
                        bankPtrEff:  hex(effectiveBank),
                        bankPtrRes:  resolvedVia,
                        bankId:      bankId,
                        bankName:    meta ? meta.name : null,
                        sourceId:    meta ? meta.source : null,
                        slot:        slot,
                        slotName:    slotName(bankId, slot),
                        slotWav:     wavForSlot(bankId, slot),
                        pan:         pan,
                        attenDb:     pan,
                        receiver:    receiver,
                        evtTgt:      receiver,
                        useStaticBuffer: (staticFlag & 0xff) !== 0,
                        loopArm:     staticFlag,
                        triggerKind: classifyTrigger(bankId, slot),
                    });
                } catch (e) {
                    emit("TriggerBankSample", { err: String(e) });
                }
            },
        });
    }

    function classifyTrigger(bankId, slot) {
        if (bankId === WEAPON_BANK) return "weapon";
        if (bankId !== DEFAULT_BANK) return KNOWN_BANKS[bankId] ? "level" : "unknown";
        if (slot === 36) return "teleport";
        if (slot >= 38 && slot <= 40) return "quip_special";
        if (slot >= 1 && slot <= 12) return "quip_table";
        if (slot === 0 || (slot >= 24 && slot <= 28) || slot === 37) return "menu";
        return SLOT_LABEL[slot] ? "pickup_or_other" : "unknown";
    }

    {
        Interceptor.attach(ADDR.ShotResolveHit, {
            onEnter(args) {
                try {
                    const s = ptr(this.context.ecx);
                    const target = args[0];
                    const vtable = rPtr(target, 0);
                    const isActor = vtable && vtable.equals(ADDR.actorVtable);
                    const shotType = rU8(s, 0xa6);
                    const shotSlot = rU8(s, 0x70);
                    const gaming = hex(rPtr(s, 0x84));
                    emit("Shot_ResolveHit", {
                        shot: {
                            ptr:             hex(s),
                            direction:       rU8(s, 0xa4),
                            ownerSlot:       rU8(s, 0xa5),
                            shotType:        shotType,
                            weaponStrength:  shotType,
                            slot:            shotSlot,
                            hitStun:         shotSlot,
                            gaming:          gaming,
                            owner:           gaming,
                        },
                        target: { ptr: hex(target), slot: rU8(target, 0x70) },
                        victim: isActor ? dumpCompact(target) : null,
                    });
                } catch (e) {
                    emit("Shot_ResolveHit", { err: String(e) });
                }
            },
        });
    }

    {
        Interceptor.attach(ADDR.TeleportTo, {
            onEnter(args) {
                try {
                    this.this_ = ptr(this.context.ecx);
                    this.a1    = args[0].toInt32();
                    this.a2    = args[1].toInt32();
                    this.a3    = args[2].toUInt32() & 0xff;
                    this.pre   = dumpCompact(this.this_);
                    this.guardAlive = this.pre.alive;
                    this.notTeleporting = this.pre.teleporting === 0;
                    const hostPtr       = rPtr(this.this_, 0x84);
                    this.guardHasHost   = !!(hostPtr) && !hostPtr.isNull();
                    this.arenaModal = null;
                    if (this.guardHasHost) {
                        const flags = rU32(hostPtr, 0x44);
                        this.arenaModal = (flags === null) ? null : ((flags & 0x10) !== 0);
                    }
                    this.visible  = null;
                    if (this.this_) {
                        const own = rU32(this.this_, 0x44);
                        this.visible = (own === null) ? null : ((own & 1) === 1);
                    }
                } catch (e) {
                    this.this_ = null;
                    this.pre   = { err: String(e) };
                }
            },
            onLeave(retval) {
                try {
                    const post = this.this_ ? dumpCompact(this.this_) : null;
                    const conditionsMet =
                        this.guardAlive === true &&
                        this.notTeleporting === true &&
                        this.guardHasHost === true &&
                        this.arenaModal === true &&
                        this.visible === true;
                    emit("OnTakeDamage", {
                        method: "CBulanek::TeleportTo",
                        x: this.a1, y: this.a2, force: this.a3 !== 0,
                        started: (retval.toInt32() & 0xff) !== 0,
                        arg1: this.a1, arg2: this.a2, arg3: this.a3,
                        retval: retval.toInt32(),
                        pre: this.pre,
                        post: post,
                        conditionsMet: conditionsMet,
                        guards: {
                            alive:           this.guardAlive,
                            notTeleporting:  this.notTeleporting,
                            notInStun:       this.notTeleporting,
                            hasGamingHost:   this.guardHasHost,
                            arenaModal:      this.arenaModal,
                            matchNotPaused:  this.arenaModal,
                            playerLiveFlag:  this.visible,
                        },
                    });
                    maybeEmitScore(snapshotPlayer(this.this_));
                } catch (e) {
                    emit("OnTakeDamage", { err: String(e) });
                }
            },
        });
    }

    {
        Interceptor.attach(ADDR.GetAttackerQuipSlot, {
            onEnter(args) {
                try {
                    this.this_   = ptr(this.context.ecx);
                    this.bulanek = dumpCompact(this.this_);
                } catch (e) { this.bulanek = { err: String(e) }; }
            },
            onLeave(retval) {
                try {
                    const slot = retval.toInt32();
                    const actor = this.bulanek;
                    const vampire = actor.slot >= 0x20 && actor.slot <= 0x23;
                    const table = attackerQuipTable();
                    const expected = vampire ? 39 : table[actor.quipIndex] ?? null;
                    emit("GetHitQuipSlot", {
                        method: "CBulanek::GetAttackerQuipSlot",
                        bulanek: actor,
                        quipIndex: actor.quipIndex,
                        bSlotKind: actor.quipIndex,
                        slot: slot,
                        slotName: slotName(DEFAULT_BANK, slot),
                        slotWav: wavForSlot(DEFAULT_BANK, slot),
                        reason: vampire ? "special_slot" : "table_lookup",
                        expectedBySlot: expected,
                        tableMatch: expected !== null ? expected === slot : null,
                        tableLearned: Object.values(table).filter(v => v !== null).length,
                    });
                    maybeEmitScore(snapshotPlayer(this.this_));
                } catch (e) {
                    emit("GetHitQuipSlot", { err: String(e) });
                }
            },
        });
    }

    Process.setExceptionHandler(function (details) {
        emit("exception", {
            type: details.type,
            address: hex(details.address),
            context: {
                eip: hex(details.context.eip || ptr(0)),
                esp: hex(details.context.esp || ptr(0)),
                eax: hex(details.context.eax || ptr(0)),
                ecx: hex(details.context.ecx || ptr(0)),
                edx: hex(details.context.edx || ptr(0)),
            },
        });
    });

    rpc.exports = {
        dumpLive: function () {

            const out = {
                t: nowMs(),
                banks: Array.from(bankPtrToId.entries()).map(([ptr, id]) => ({
                    ptr, id, name: (KNOWN_BANKS[id] || {}).name || null,
                    file: (KNOWN_BANKS[id] || {}).file || null,
                })),
                scoreboard: dumpPlayerScores(),
            };
            return JSON.stringify(out, null, 2);
        },
        scoreboard: function () {

            const rows = dumpPlayerScores().map(r => ({
                ...r,
                score: (r.kills|0) - (r.deaths|0),
            }));
            rows.sort((a, b) => b.score - a.score);
            return JSON.stringify(rows, null, 2);
        },
        banks: function () { return JSON.stringify(KNOWN_BANKS, null, 2); },
        quipTable: function () { return JSON.stringify(attackerQuipTable(), null, 2); },
        setNLives: function (n, slot) {
            if (n === null || n === undefined || n === "null") {
                nLivesOverride = null;
                nLivesOverrideSlot = null;
                return JSON.stringify({ active: false });
            }
            const nNum = Number(n);
            if (!Number.isFinite(nNum)) {
                return JSON.stringify({ error: "n must be a number or null" });
            }
            nLivesOverride = nNum;
            nLivesOverrideSlot = (slot === null || slot === undefined)
                ? null : Number(slot);
            return JSON.stringify({
                active: true,
                nLives: nLivesOverride,
                slot:  nLivesOverrideSlot,
                appliedSoFar: nLivesTrace.overridden,
            });
        },
        nLivesStatus: function () {
            return JSON.stringify({
                override:        nLivesOverride,
                overrideSlot:    nLivesOverrideSlot,
                totalCtorCalls:  nLivesTrace.total,
                overriddenCalls: nLivesTrace.overridden,
                bySlot:          nLivesTrace.bySlot,
            }, null, 2);
        },
        gameModes: function () {

            return JSON.stringify([
                gameMode("time", 180, 0x08614c, 0x0860f0, 0x0861dc),
                gameMode("kill", 30, 0x08615c, 0x086120, 0x086218),
                gameMode("lives", 30, 0x085754, 0x085768, 0x085710),
            ], null, 2);
        },
        die: function () { Interceptor.detachAll(); Process.exit(0); },
    };

    {
        Interceptor.attach(ADDR.CBulanekCtor, {
            onEnter(args) {
                this.this_      = this.context.ecx;
                this.slotKind   = args[1].toInt32() & 0xff;
                this.nLivesOrig = safe(() => args[5].toInt32(), null);
                this.nLivesUsed = this.nLivesOrig;
                nLivesTrace.total++;
                nLivesTrace.bySlot[this.slotKind] =
                    (nLivesTrace.bySlot[this.slotKind] || 0) + 1;

                const slotFilterOk = (nLivesOverrideSlot === null) ||
                                     (this.slotKind === nLivesOverrideSlot);
                if (nLivesOverride !== null && slotFilterOk && this.nLivesOrig !== null) {
                    args[5] = ptr(nLivesOverride);
                    this.nLivesUsed = nLivesOverride;
                    nLivesTrace.overridden++;
                }
            },
            onLeave(retval) {
                try {
                    const committed = rS32(this.this_, 0x18c);
                    emit("ctor", {
                        ptr:          this.this_ ? this.this_.toString() : null,
                        slotKind:     this.slotKind,
                        slot:         this.slotKind,
                        quipIndex:    rU8(this.this_, 0x124),
                        hitsRemaining: committed,
                        nLivesArg:    this.nLivesOrig,
                        nLivesUsed:   this.nLivesUsed,
                        nLivesCommit: committed,
                        override:     nLivesOverride,
                        overrideHit:  this.nLivesUsed !== this.nLivesOrig,
                    });
                } catch (e) {
                    emit("ctor", { err: String(e) });
                }
            },
        });
    }

    function readElapsedMs() {
        try { return ADDR.elapsedMilliseconds.readU32(); } catch (e) { return null; }
    }
    function readTimeGetTime() {

        try {
            const w = Process.findModuleByName("winmm.dll");
            if (!w) return null;
            const f = w.findExportByName("timeGetTime");
            if (!f) return null;
            const fn = new NativeFunction(f, "uint32", []);
            return fn();
        } catch (e) { return null; }
    }
    function readGameSeed(game) {
        return rU32(game, 0xd4);
    }

    {
        Interceptor.attach(ADDR._srand, {
            onEnter(args) {
                const seed = args[0].toUInt32();
                const elapsedMs = readElapsedMs();
                const tgm = readTimeGetTime();
                const evt = {
                    t:         nowMs(),
                    where:     "_srand",
                    seed:      seed,
                    elapsedMs: elapsedMs,
                    timeGetTime:tgm,
                    tgmMod24h: tgm !== null ? (tgm % 86400000) : null,
                    tgmAsUptimeMod24h: tgm !== null ? formatUptime(tgm) : null,
                };

                emit("seed", evt);
                const YEL = "\x1b[33m", RST = "\x1b[0m";
                console.log(`${YEL}[SEED] _srand(0x${seed.toString(16).padStart(8, "0")})  ` +
                        `g_dwElapsedMs=${elapsedMs}  timeGetTime=${tgm} (mod24h=${evt.tgmMod24h}, ${evt.tgmAsUptimeMod24h})${RST}`);
            },
        });
    }

    {
        Interceptor.attach(ADDR.CBulanci_OnCreate, {
            onEnter(args) {
                const elapsedMs = readElapsedMs();
                const tgm = readTimeGetTime();
                const evt = {
                    t:         nowMs(),
                    where:     "CBulanci_OnCreate.before_srand",
                    elapsedMs: elapsedMs,
                    timeGetTime: tgm,
                    tgmMod24h: tgm !== null ? (tgm % 86400000) : null,
                    tgmAsUptimeMod24h: tgm !== null ? formatUptime(tgm) : null,
                };

                emit("seed", evt);
                const YEL = "\x1b[33m", RST = "\x1b[0m";
                console.log(`${YEL}[SEED] app-launch path about to call srand  ` +
                        `g_dwElapsedMs=${elapsedMs}  timeGetTime=${tgm} (${evt.tgmAsUptimeMod24h})${RST}`);
            },
        });
    }

    Interceptor.attach(ADDR.CGaming_ctor, {
        onEnter(args) {
            const owner = args[0];
            const seed = readGameSeed(owner);
            const evt = {
                t: nowMs(),
                where: "CGaming_ctor.before_srand",
                thisPtr: hex(this.context.ecx),
                ownerArgPtr: hex(owner),
                seedFromOwnerArg: seed,
                seed,
                elapsedMs: readElapsedMs(),
                timeGetTime: readTimeGetTime(),
            };

            emit("seed", evt);
        },
    });

    {
        Interceptor.attach(ADDR.OpenNetworkSession, {
            onEnter(args) {
                this.this_ = this.context.ecx;
                this.before = readGameSeed(this.this_);
                this.beforeElapsedMs = readElapsedMs();
                this.beforeTgm = readTimeGetTime();
            },
            onLeave(retval) {
                try {
                    const after = readGameSeed(this.this_);
                    const afterElapsedMs = readElapsedMs();
                    const afterTgm = readTimeGetTime();
                    const evt = {
                        t:        nowMs(),
                        where:    "CMenu_OpenNetworkSession",
                        method:   "CGame::OpenNetworkSession",
                        seed:     after,
                        thisPtr:  this.this_ ? this.this_.toString() : null,
                        before0xd4: this.before,
                        after0xd4:  after,
                        delta:      (after !== null && this.before !== null) ? (after - this.before) : null,
                        beforeElapsedMs: this.beforeElapsedMs,
                        afterElapsedMs:  afterElapsedMs,
                        elapsedMsDelta:  (afterElapsedMs !== null && this.beforeElapsedMs !== null)
                                          ? (afterElapsedMs - this.beforeElapsedMs) : null,
                        beforeTgm: this.beforeTgm,
                        afterTgm:  afterTgm,
                        matchesG_dwElapsedMs: after !== null && after === this.beforeElapsedMs,
                    };

                    emit("seed", evt);
                    const YEL = "\x1b[33m", RST = "\x1b[0m";
                    console.log(`${YEL}[SEED] CGame::OpenNetworkSession  this+0xd4: 0x${(this.before||0).toString(16)} -> 0x${(after||0).toString(16)}  ` +
                        `seed=0x${(after||0).toString(16)} (g_dwElapsedMs@entry=0x${(this.beforeElapsedMs||0).toString(16)})  ` +
                        `match?${evt.matchesG_dwElapsedMs}${RST}`);
                } catch (e) {
                    emit("seed", { where: "CMenu_OpenNetworkSession", err: String(e) });
                }
            },
        });
    }

    function formatUptime(tgm) {
        if (tgm === null) return null;
        const ms   = tgm % 86400000;
        const h    = Math.floor(ms / 3600000);
        const m    = Math.floor((ms % 3600000) / 60000);
        const s    = Math.floor((ms % 60000) / 1000);
        const mil  = ms % 1000;
        return `${String(h).padStart(2,"0")}:${String(m).padStart(2,"0")}:${String(s).padStart(2,"0")}.${String(mil).padStart(3,"0")}`;
    }

    Interceptor.attach(ADDR.StartGame, {
        onEnter() {
            const game = this.context.ecx;
            const seed = readGameSeed(game);
            emit("seed", {
                t: nowMs(),
                where: "StartGame.enter",
                pThis: hex(game),
                beforeVal: seed,
                seed,
                elapsedMs: readElapsedMs(),
            });
        },
    });

    emit("ready", {
        module: MOD.name,
        base:   hex(MOD.base),
        slide:  SLIDE.toInt32(),
        bankCatalog: new Set(Object.values(KNOWN_BANKS)).size,
        knownSlots:  Object.keys(SLOT_LABEL).length,
    });
})();
