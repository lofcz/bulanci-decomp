#include "CSessionList.h"
#include "CSessionItem.h"
#include "CListViewer.h"
#include "CStartGame2.h"
#include "CGame.h"
#include "CDSApiException.h"
#include "CTcpIpConfig.h"
#include "CGameView.h"
#include "CGameCounter.h"
#include "CDirectKeyb.h"
#include "CDSApp.h"
#include "CDSException.h"
#include "CMsgDialog.h"
#include "CDSSimpleException.h"
#include "CLevelScore.h"
#include "CDSDirectPlay.h"
#include "CDSDirectXException.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CGaming.h"
#include "IDSStream.h"
#include "_Globals.h"
#include <stddef.h>
#include <string.h>

extern "C" __declspec(dllimport) BOOL __stdcall GetComputerNameW(wchar_t*, DWORD*);

namespace {
    enum JoinError { SessionStarted, SessionFull, NoSharedLevel };
    enum {
        ComputerNameCapacity = 35, LevelIdLength = 36, SharedLevelCapacity = 512,
        LobbyPacketSize = 16384, PacketSize = 4096,
        TextCapacity = (PacketSize - 2) / sizeof(wchar_t)
    };
    enum NetCommand {
        NetJoin = 0,
        NetRoster = 1,
        NetRename = 2,
        NetColor = 3,
        NetGameType = 4,
        NetLevel = 5,
        NetChat = 6,
        NetCountdown = 7,
        NetReady = 8,
        NetProgress = 9,
        NetPauseState = 10,
        NetEndRound = 11,
        NetEquipWeapon = 12,
        NetInput = 13,
        NetFire = 14,
        NetHit = 15,
        NetRespawn = 16,
        NetReload = 17,
        NetTime = 18,
        NetSpecialPickupSpawn = 19,
        NetSpecialPickup = 20,
        NetScript = 21,
        NetStartBonus = 22,
        NetEndBonus = 23,
        NetPickupSpawn = 24,
        NetPickup = 25,
        NetWeaponMode = 100
    };

#pragma pack(push, 1)
    struct JoinMessage {
        uchar type, version, playerCount;
        int levelCount;
        char computerName[ComputerNameCapacity];
        char levels[LobbyPacketSize - 3 - sizeof(int) - ComputerNameCapacity];
    };
    struct RosterHeader {
        uchar type;
        uint recipient;
        uchar limit, count;
        uchar versions[GameSlot::PlayerCount];
        uint playerIds[GameSlot::PlayerCount];
        uint seed;
        int levelCount;
    };
    struct RosterMessage {
        RosterHeader header;
        char levels[LobbyPacketSize - sizeof(RosterHeader)];
    };
    struct PlayerMessage {
        uchar type, slot;
    };
    struct WeaponMessage {
        uchar type, slot, kind;
    };
    struct PickupMessage {
        uchar type, itemSlot, kind, slot;
    };
    struct PeerStateMessage {
        uchar type, slot, state;
    };
    struct BonusMessage {
        uchar type, kind, player;
    };
    struct CountdownStepMessage {
        uchar type, step;
    };
    struct EndRoundMessage {
        uchar type, completed;
    };
    struct ColorMessage {
        uchar type, player, color;
    };
    struct GameTypeMessage {
        uchar type, gameType;
        uint value;
    };
    struct RoundMessage {
        uchar type, state;
        uint value;
    };
    struct OptionMessage {
        uchar type, weaponMode;
    };
    struct RenameMessage {
        uchar type, player;
        wchar_t name[TextCapacity];
    };
    struct CountdownMessage {
        uchar type;
        ushort seconds;
    };
    struct ChatMessage {
        uchar type, color;
        wchar_t text[TextCapacity];
    };
    struct LevelMessage {
        uchar type;
        char level[LevelIdLength + 1];
        void SetLevel(const char* source) {
            char* destination = level;
            while ((*destination++ = *source++) != 0) {}
        }
    };
    struct SpecialPickupSpawnMessage {
        uchar type;
        short x, y;
    };
    struct PickupSpawnMessage {
        uchar type, kind, slot;
        short x, y;
    };
    struct PlayerStateMessage {
        uchar type, slot, state;
        short x, y;
    };
    struct HitMessage {
        uchar type, slot, owner, direction;
        short x, y;
    };
    struct ScriptMessage {
        uchar type;
        ushort size;
        uchar payload[PacketSize - sizeof(uchar) - sizeof(ushort)];
    };
    union NetworkMessage {
        uchar type;
        JoinMessage join;
        RosterMessage roster;
        ColorMessage color;
        RenameMessage rename;
        GameTypeMessage gameType;
        OptionMessage option;
        LevelMessage level;
        ChatMessage chat;
        CountdownStepMessage countdown;
        PeerStateMessage peer;
        RoundMessage progress;
        WeaponMessage weapon;
        PlayerStateMessage playerState;
        PlayerMessage player;
        HitMessage hit;
        EndRoundMessage endRound;
        CountdownMessage time;
        SpecialPickupSpawnMessage specialPickup;
        PickupSpawnMessage spawn;
        PickupMessage pickup;
        ScriptMessage script;
        BonusMessage bonus;
    };
#pragma pack(pop)

    STATIC_ASSERT(sizeof(GameTypeMessage) == 6);
    STATIC_ASSERT(sizeof(LevelMessage) == 38);
    STATIC_ASSERT(sizeof(RenameMessage) == 4096);
    STATIC_ASSERT(sizeof(JoinMessage) == 0x4000);
    STATIC_ASSERT(sizeof(RosterHeader) == 35);
    STATIC_ASSERT(sizeof(RosterMessage) == LobbyPacketSize);
    STATIC_ASSERT(sizeof(HitMessage) == 8);
    STATIC_ASSERT(sizeof(CountdownMessage) == 3);
    STATIC_ASSERT(sizeof(ChatMessage) == 4096);
    STATIC_ASSERT(sizeof(PlayerStateMessage) == 7);
    STATIC_ASSERT(sizeof(ScriptMessage) == 4096);
}

const GUID bulanciApplicationGuid = {0x739ecd1d, 0x7ddc, 0x4116, {0x84, 0x44, 0x38, 0xf6, 0x77, 0xcb, 0x32, 0x9f}};
static const uchar maxAmmoForKind[6] = {5, 4, 4, 1, 4, 2};

unsigned int basePlayerPalette[256] = {
    0x00000000, 0x000000ab, 0x0000ab00, 0x0000abab, 0x00ab0000, 0x00ab00ab, 0x00ab5700, 0x00ababab,
    0x00575757, 0x005757ff, 0x0057ff57, 0x0057ffff, 0x00ff5757, 0x00ff57ff, 0x00ffff57, 0x00ffffff,
    0x00efefef, 0x00dfdfdf, 0x00d3d3d3, 0x00c3c3c3, 0x00b7b7b7, 0x00ababab, 0x009b9b9b, 0x008f8f8f,
    0x007f7f7f, 0x00737373, 0x00676767, 0x00575757, 0x004b4b4b, 0x003b3b3b, 0x002f2f2f, 0x00232323,
    0x00ff0000, 0x00ef0000, 0x00e30000, 0x00d70000, 0x00cb0000, 0x00bf0000, 0x00b30000, 0x00a70000,
    0x009b0000, 0x008b0000, 0x007f0000, 0x00730000, 0x00670000, 0x005b0000, 0x004f0000, 0x00430000,
    0x00ffdbdb, 0x00ffbbbb, 0x00ff9f9f, 0x00ff7f7f, 0x00ff5f5f, 0x00ff4343, 0x00ff2323, 0x00ff0000,
    0x00ffab5f, 0x00ff9b43, 0x00ff8b23, 0x00ff7b00, 0x00e76f00, 0x00cf6300, 0x00b75700, 0x009f4f00,
    0x00ffffdb, 0x00fbfbb3, 0x00fbf787, 0x00f7f363, 0x00f7ef3b, 0x00efe733, 0x00ebdf2b, 0x00e3d727,
    0x00dbcb1f, 0x00d3c31b, 0x00cbb713, 0x00c3af0f, 0x00bba70b, 0x00b39b07, 0x00ab9300, 0x00a38b00,
    0x00d3ff5f, 0x00c7ff43, 0x00b7ff23, 0x00a3ff00, 0x0093e700, 0x0083cf00, 0x0077b700, 0x00639f00,
    0x00dbffdb, 0x00bfffbb, 0x009fff9f, 0x0083ff7f, 0x0063ff5f, 0x0043ff43, 0x0023ff23, 0x0000ff00,
    0x0000ff00, 0x0000ef00, 0x0000e300, 0x0000d700, 0x0007cb00, 0x0007bf00, 0x0007b300, 0x0007a700,
    0x00079b00, 0x00078b00, 0x00077f00, 0x00077300, 0x00076700, 0x00075b00, 0x00074f00, 0x00074300,
    0x00f3f3fb, 0x00e7e7f7, 0x00dfdff3, 0x00d7d7ef, 0x00cfcfeb, 0x00c7c7e7, 0x00bfbfe3, 0x00b7b7df,
    0x00afafdb, 0x00a7a7d7, 0x009f9fd3, 0x009797cf, 0x009393cb, 0x008b8bc7, 0x008383c3, 0x007b7bbf,
    0x007777bb, 0x006f6fb7, 0x006b6bb3, 0x006363af, 0x005f5fab, 0x005757a7, 0x005353a3, 0x004f4f9f,
    0x0047479b, 0x00434397, 0x003f3f93, 0x003b3b8f, 0x0033338b, 0x002f2f87, 0x002b2b83, 0x0027277f,
    0x0023237b, 0x00232377, 0x001f1f73, 0x001b1b6f, 0x0017176b, 0x00131367, 0x000f0f63, 0x000f0f5f,
    0x000b0b5b, 0x00070757, 0x00070757, 0x00070753, 0x0000004f, 0x0000004b, 0x00000047, 0x00000043,
    0x00ffdbc3, 0x00ffd3b3, 0x00ffcba7, 0x00ffc39b, 0x00ffbb8f, 0x00ffb37f, 0x00ffab73, 0x00ffa367,
    0x00ff9b57, 0x00ff934b, 0x00ff8b3f, 0x00ff8333, 0x00ff7b23, 0x00ff7317, 0x00ff6b0b, 0x00ff6300,
    0x00ffebe7, 0x00f7dfd7, 0x00efd3cb, 0x00e7c7bf, 0x00e3bbaf, 0x00dbb3a3, 0x00d3a797, 0x00cb9f8b,
    0x00c79783, 0x00bf8f77, 0x00b7876f, 0x00b37f63, 0x00ab775b, 0x00a36f53, 0x009b674b, 0x00976343,
    0x008f5f3f, 0x00875b3b, 0x00835737, 0x007b5333, 0x00734f2f, 0x006b4b2b, 0x00674b27, 0x005f4727,
    0x00574323, 0x00533b1f, 0x004b3b1b, 0x00433317, 0x003f2f17, 0x00372b13, 0x002f270f, 0x002b230f,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00ffffff,
};

uint playerTints[9] = {
    0x00088d00, 0x00cf5757, 0x009c7157, 0x00d73308, 0x00b3a900,
    0x00bb64bb, 0x007b7bc0, 0x005f5f5f, 0x00888888
};
const char* bonusKeySequences[3] = { "442", "232", "324" };

// !FUNC 0x0047ba70 BEGIN
ClassRegEntry gameClass(CGame::ClassId, &objectClass, CGame::CreateObject);
// !FUNC 0x0047ba70 END

// !FUNC 0x0047e1c0 BEGIN
// !FUNC 0x0047e1c0 END

// !FUNC 0x0047baa0 BEGIN
CDSInterfaceLink gameUpdated(&gameClass, &updatedInterface,
    CastClassInterface<CGame, IDSUpdated>);
// !FUNC 0x0047baa0 END

// !FUNC 0x0047e1d0 BEGIN
// !FUNC 0x0047e1d0 END

// !FUNC 0x0047bad0 BEGIN
CDSInterfaceLink gameSubject(&gameClass, &subjectInterface,
    CastClassInterface<CGame, IDSSubject>);
// !FUNC 0x0047bad0 END

// !FUNC 0x0047e1e0 BEGIN
// !FUNC 0x0047e1e0 END

// !FUNC 0x00412490 BEGIN
uchar CGame::GetMaxAmmoForKind(uchar kind) const {
    return maxAmmoForKind[kind];
}
// !FUNC 0x00412490 END

// !FUNC 0x00412660 BEGIN
uchar CGame::GetModeAndScoreLimit(uint& limit) const {
    limit = round.scoreLimits[round.gameType];
    return round.gameType;
}
// !FUNC 0x00412660 END

// !FUNC 0x004128a0 BEGIN
void CGame::SetPlayerDeathCount(uchar slot, int deaths) {
    if (slot < GameSlot::PlayerCount) {
        players[slot].deathCount = deaths;
        if (round.gameType == CBulanciConfigStore::DeathLimit &&
            static_cast<int>(round.scoreLimits[CBulanciConfigStore::DeathLimit]) == deaths)
            players[slot].eliminationOrder = nextEliminationOrder++;
    }
}
// !FUNC 0x004128a0 END

// !FUNC 0x004127d0 BEGIN
void CGame::ThrowPendingException() {
    CDSException* exception = pendingException;
    pendingException = 0;
    throw exception;
}
// !FUNC 0x004127d0 END

// !FUNC 0x00412640 BEGIN
uchar CGame::FirstBindingIndex() const {
    switch (config.localPlayerCount) {
    case 2: return 1;
    case 3: return 3;
    default: return 0;
    }
}
// !FUNC 0x00412640 END

// !FUNC 0x00413620 BEGIN
void CGame::LoadLocalPlayerBindings() {
    int player = config.firstLocalPlayer;
    localSlot = slotCount;
    Slot* local = 0;
    while (localSlot--) {
        if (slots[localSlot].playerId == config.playerId) {
            local = &slots[localSlot];
            break;
        }
    }
    for (int i = 0; i < GameSlot::PlayerCount; ++i)
        players[i].color = 0;
    int binding = FirstBindingIndex();
    for (int i = 0; i < config.localPlayerCount; ++i) {
        players[player].slot = local;
        players[player].name = config.bindings[binding].name;
        players[player].color = config.bindings[binding].color;
        players[player].profile = config.bindings[binding].profile;
        ++binding;
        ++player;
    }
    if (playerCount == 1) {
        round.gameType = CBulanciConfigStore::TimeLimit;
        round.scoreLimits[CBulanciConfigStore::TimeLimit] = 150;
        round.weaponMode = CBulanciConfigStore::AllWeapons;
    } else {
        round = config.round;
    }
    selectedLevel = 0;
    if (!level.Length() && levelNames.count > 0)
        level = levelNames.entries[0];
    for (int i = 0; i < slotCount; ++i)
        slots[i].state = GamePeer::InLobby;
}
// !FUNC 0x00413620 END

// !FUNC 0x00413390 BEGIN
bool CGame::AppendKeyToInputBuffer(uchar key, bool pressed) {
    if (!roundActive)
        return false;
    if (modalChild && pressed && key >= VK_F5 && key <= VK_F8 && bonusKeyCount + 1 < sizeof(bonusKeys)) {
        bonusKeys[bonusKeyCount] = '1' + (key - VK_F5);
        ++bonusKeyCount;
        if (Scheduler_IsSlotSuspended(BonusKeyTimer))
            Scheduler_ResumeSlot(BonusKeyTimer, EventSlot::Now);
        else
            Scheduler_SetEventLastFireMs(BonusKeyTimer, EventSlot::Now);
        return true;
    }
    return false;
}
// !FUNC 0x00413390 END

// !FUNC 0x00414640 BEGIN
void CGame::SyncLobbySettings() {
    uchar first = config.firstLocalPlayer;
    uchar end = first + config.localPlayerCount;
    for (uchar player = first; player < end; ++player) {
        NotifyPlayerColor(player, 0, true);
        NotifyPlayerName(player, 0, true);
    }
    if (!FirstLocalPlayer()) {
        NotifyGameType(0, true);
        NotifySelectedLevel(0, true);
        NotifyGameOption(0, true);
    }
}
// !FUNC 0x00414640 END

// !FUNC 0x00414dd0 BEGIN
void CGame::OpenNetworkSession() {
    try {
        selectedLevel = 0;
        wchar_t computer[ComputerNameCapacity];
        DWORD length = ComputerNameCapacity;
        if (!GetComputerNameW(computer, &length))
            CDSApiException::CDSApiException_ThrowFromGetLastError();
        _wcslwr(computer);
        config.localPlayerCount = config.lobby[CBulanciConfigStore::LocalCountIndex] + 1;
        config.playerId = 0;
        bufferingMessages = false;
        playerCount = 0;
        joinedPlayers = 0;
        slotCount = 0;
        for (int i = 0; i < GameSlot::PlayerCount; ++i) {
            slots[i].pauseState = 0;
            players[i].scoreBySlot[0] = 0;
            players[i].scoreBySlot[1] = 0;
            players[i].scoreBySlot[2] = 0;
            players[i].scoreBySlot[3] = 0;
        }
        if (!config.lobby[CBulanciConfigStore::JoinGame]) {
            playerCount = config.lobby[CBulanciConfigStore::PlayerCountIndex] + 1;
            config.firstLocalPlayer = 0;
            levelNames.Clear();
            int count = config.levels.size;
            for (int i = 0; i < count; ++i) {
                CBulanciConfigStore::Level* entry = config.LevelAt(i);
                levelNames.Add(entry->name, 0, true);
            }
            CGame_InitPlayerSlotFromDefaults(0);
            ++slotCount;
            seed = elapsedMilliseconds;
            if (config.localPlayerCount < playerCount) {
                network = new CDSDirectPlay;
                switch (config.lobby[CBulanciConfigStore::Provider]) {
                case CBulanciConfigStore::TcpIp: network->ConnectLobby(DPSPGUID_TCPIP, bulanciApplicationGuid); break;
                case CBulanciConfigStore::Ipx: network->ConnectLobby(DPSPGUID_IPX, bulanciApplicationGuid); break;
                default: CDSSimpleException::CDSSimpleException_Throw(CDSException::Cancelled, GameText::OperationCancelled);
                }
                network->HostSession(reinterpret_cast<const char*>(computer));
                sessionState = WaitingForPlayers;
                config.playerId = slots[0].playerId = network->LocalPlayerId();
                for (uchar i = 0; i < config.localPlayerCount; ++i)
                    players[i].slot = &slots[0];
                joinedPlayers = config.localPlayerCount;
                ShowConnectingDialog();
            }
        } else {
            config.firstLocalPlayer = GameSlot::None;
            network = new CDSDirectPlay;
            switch (config.lobby[CBulanciConfigStore::Provider]) {
            case CBulanciConfigStore::TcpIp: {
                CDsString host;
                CTcpIpConfig dialog;
                DoModalChild(&dialog, false);
                dialog.CDSView::SaveViewData(&host);
                network->ConnectTCP(DPSPGUID_TCPIP, bulanciApplicationGuid, reinterpret_cast<const char*>(host.c_str()), 0);
                break;
            }
            case CBulanciConfigStore::Ipx: network->ConnectLobby(DPSPGUID_IPX, bulanciApplicationGuid); break;
            default: CDSSimpleException::CDSSimpleException_Throw(CDSException::Cancelled, GameText::OperationCancelled);
            }
            GUID instance;
            PickSession(instance);
            sessionState = Joining;
            network->JoinSession(instance);
            config.playerId = network->LocalPlayerId();
            uchar packet[LobbyPacketSize];
            JoinMessage& message = *reinterpret_cast<JoinMessage*>(packet);
            message.type = NetJoin;
            message.playerCount = config.localPlayerCount;
            message.version = config.version;
            message.levelCount = config.levels.size;
            char* destination = message.levels;
            for (int i = config.levels.size; i--; ) {
                CBulanciConfigStore::Level* entry = config.LevelAt(i);
                memcpy(destination, CDsShortNarrowConversion(entry->name.c_str()).text, LevelIdLength);
                destination += LevelIdLength;
            }
            network->Send(DPID_ALLPLAYERS, &message, offsetof(JoinMessage, levels) + message.levelCount * LevelIdLength, DPSEND_GUARANTEED);
            ShowConnectingDialog();
        }
        if (network)
            bufferedMessages.CDSEasyMemStream_InitBackingBuffer(8192, 4096);
        LoadLocalPlayerBindings();
        sessionState = Configuring;
        ShowLobby();
    } catch (CDSException*) {
        ResetForLobby();
        throw;
    }
}
// !FUNC 0x00414dd0 END

// !FUNC 0x00412680 BEGIN
int CGame::GetPlayerScoreForMode(uchar slot) const {
    switch (round.gameType) {
    case CBulanciConfigStore::ScoreLimit:
        return players[slot].score;
    case CBulanciConfigStore::TimeLimit:
        return players[slot].score - players[slot].deathCount;
    default:
        return round.scoreLimits[CBulanciConfigStore::DeathLimit] - players[slot].deathCount;
    }
}
// !FUNC 0x00412680 END

// !FUNC 0x004126e0 BEGIN
int CGame::GetPlayerScoreForRanking(uchar slot) const {
    int score = GetPlayerScoreForMode(slot);
    if (round.gameType == CBulanciConfigStore::DeathLimit && !score)
        score = players[slot].eliminationOrder - GameSlot::PlayerCount;
    return score;
}
// !FUNC 0x004126e0 END

// !FUNC 0x00414250 BEGIN
void CGame::SetCommStream(IDSStream* stream) {
    stream->AddRef();
    commStream.Reset(stream);
}
// !FUNC 0x00414250 END

// !FUNC 0x00412930 BEGIN
uchar CGame::GetPlayerColor(uchar slot) const {
    return players[slot].color;
}
// !FUNC 0x00412930 END

// !FUNC 0x00412910 BEGIN
const CDsString& CGame::GetPlayerName(uchar slot) const {
    return players[slot].name;
}
// !FUNC 0x00412910 END

// !FUNC 0x00412b60 BEGIN
void CGame::SendPlayerFire(uchar slot) {
    if (network) {
        PlayerMessage message = {NetFire, slot};
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412b60 END

// !FUNC 0x00412df0 BEGIN
void CGame::SendCustomScriptPayload(IDSStream* stream) {
    if (network) {
        ScriptMessage message;
        message.type = NetScript;
        message.size = static_cast<ushort>(stream->GetSize());
        stream->Seek(0, IDSStream::SeekFromStart);
        stream->ReadBytes(message.payload, message.size);
        network->Send(DPID_ALLPLAYERS, &message, offsetof(ScriptMessage, payload) + message.size, DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412df0 END

// !FUNC 0x00412c70 BEGIN
void CGame::NotifyPlayerColor(uchar player, IDSEventHandler* except, bool send) {
    BroadcastEvent(GameEvent::PlayerColor, player, 0, except);
    if (network && send) {
        ColorMessage message;
        message.type = NetColor;
        message.player = player;
        message.color = players[player].color;
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412c70 END

// !FUNC 0x00412cd0 BEGIN
void CGame::NotifyGameType(IDSEventHandler* except, bool send) {
    BroadcastEvent(GameEvent::GameType, 0, 0, except);
    if (network && send) {
        GameTypeMessage message;
        message.type = NetGameType;
        message.value = round.scoreLimits[round.gameType];
        message.gameType = round.gameType;
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412cd0 END

// !FUNC 0x00412d40 BEGIN
void CGame::NotifyGameOption(IDSEventHandler* except, bool send) {
    BroadcastEvent(GameEvent::WeaponMode, 0, 0, except);
    if (network && send && config.supportsWeaponMode) {
        OptionMessage message;
        message.type = NetWeaponMode;
        message.weaponMode = round.weaponMode;
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412d40 END

// !FUNC 0x00412e90 BEGIN
void CGame::SetPlayerColor(uchar player, uchar color, IDSEventHandler* except) {
    if (players[player].color != color) {
        players[player].color = color;
        NotifyPlayerColor(player, except, true);
    }
}
// !FUNC 0x00412e90 END

// !FUNC 0x00412ed0 BEGIN
void CGame::SetGameType(uchar gameType, uint value, IDSEventHandler* except) {
    if (round.gameType != gameType || round.scoreLimits[gameType] != value) {
        round.gameType = gameType;
        round.scoreLimits[gameType] = value;
        NotifyGameType(except, true);
    }
}
// !FUNC 0x00412ed0 END

// !FUNC 0x00412f10 BEGIN
void CGame::SetGameOption(uchar option, IDSEventHandler* except) {
    if (round.weaponMode != option) {
        round.weaponMode = option;
        NotifyGameOption(except, true);
    }
}
// !FUNC 0x00412f10 END

// !FUNC 0x004139b0 BEGIN
void CGame::NotifyPlayerName(uchar player, IDSEventHandler* except, bool send) {
    BroadcastEvent(GameEvent::PlayerName, player, 0, except);
    if (network && send) {
        RenameMessage message;
        message.type = NetRename;
        message.player = player;
        const CDsString& name = players[player].name;
        int length = name.Length();
        const wchar_t* text = name.c_str();
        uint bytes = (length + 1) * sizeof(wchar_t);
        memcpy(message.name, text, bytes);
        network->Send(DPID_ALLPLAYERS, &message, offsetof(RenameMessage, name) + bytes, DPSEND_GUARANTEED);
    }
}
// !FUNC 0x004139b0 END

// !FUNC 0x00413a80 BEGIN
void CGame::SetPlayerName(uchar player, CDsString name, IDSEventHandler* except) {
    if (players[player].name.Compare(name)) {
        players[player].name = name;
        NotifyPlayerName(player, except, true);
    }
}
// !FUNC 0x00413a80 END

// !FUNC 0x00414340 BEGIN
void CGame::NotifySelectedLevel(IDSEventHandler* except, bool send) {
    BroadcastEvent(GameEvent::Level, 0, 0, except);
    if (network && send) {
        LevelMessage message;
        message.type = NetLevel;
        message.SetLevel(CDsShortNarrowConversion(level.c_str()).text);
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00414340 END

// !FUNC 0x00414420 BEGIN
void CGame::SetSelectedLevel(CDsString name, IDSEventHandler* except) {
    if (level.Compare(name)) {
        level = name;
        selectedLevel = 0;
        NotifySelectedLevel(except, true);
    }
}
// !FUNC 0x00414420 END

// !FUNC 0x00413560 BEGIN
CBulanciConfigStore::Level* CGame::FindResourceByName(CDsString name) {
    for (int i = config.levels.size; i; ) {
        CBulanciConfigStore::Level* entry = config.LevelAt(--i);
        if (!entry->name.Compare(name))
            return entry;
    }
    return 0;
}
// !FUNC 0x00413560 END

// !FUNC 0x00413b20 BEGIN
CDSObject* CGame::GetResource(uint id) {
    if (id >= FirstLevelResource) {
        if (!selectedLevel)
            selectedLevel = FindResourceByName(level);
        return selectedLevel->storage->GetResource(id, 0);
    }
    return dsApp->resources->GetResource(id, 0);
}
// !FUNC 0x00413b20 END

// !FUNC 0x00413200 BEGIN
CGame::ColorSeed CGame::CopyDefaultPaletteSeed(int team) {
    return ColorSeed(playerTints[team]);
}
// !FUNC 0x00413200 END

// !FUNC 0x00413220 BEGIN
void CGame::BuildPaletteLut(uint* palette, ColorSeed tint) {
    enum { TintIndex = 127, Highlights = 15, Shadows = 24 };
    memcpy(palette, basePlayerPalette, sizeof(basePlayerPalette));
    CDSColor* colors = reinterpret_cast<CDSColor*>(palette);
    colors[TintIndex].value = tint.value;
    for (int i = 0; i < Highlights; ++i) {
        colors[TintIndex - Highlights + i].red =
            tint.channels.red + (Highlights - i) * (255 - tint.channels.red) / Highlights;
        colors[TintIndex - Highlights + i].green =
            tint.channels.green + (Highlights - i) * (255 - tint.channels.green) / Highlights;
        colors[TintIndex - Highlights + i].blue =
            tint.channels.blue + (Highlights - i) * (255 - tint.channels.blue) / Highlights;
    }
    for (int i = 0; i < Shadows; ++i) {
        colors[TintIndex + 1 + i].red =
            tint.channels.red - (i + 1) * tint.channels.red / Shadows;
        colors[TintIndex + 1 + i].green =
            tint.channels.green - (i + 1) * tint.channels.green / Shadows;
        colors[TintIndex + 1 + i].blue =
            tint.channels.blue - (i + 1) * tint.channels.blue / Shadows;
    }
}
// !FUNC 0x00413220 END

// !FUNC 0x00413c50 BEGIN
void CGame::BuildTeamPaletteLut(uint* palette, int team) {
    BuildPaletteLut(palette, CopyDefaultPaletteSeed(team));
}
// !FUNC 0x00413c50 END

// !FUNC 0x00414a80 BEGIN
CGame::CGame() {
    app = dsApp;
    pendingException = 0;
    network = 0;
    modalChild = 0;
    keyboard = 0;
    selectedLevel = 0;
    ResetForLobby();
    const uint flags = EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat;
    Scheduler_RegisterEventSlot(KeyboardTimer, 1, flags);
    Scheduler_RegisterEventSlot(BonusKeyTimer, 400, flags);
    Scheduler_RegisterEventSlot(MinuteTimer, 60000, flags);
    Scheduler_RegisterEventSlot(NetworkTimer, 1, flags);
    Scheduler_RegisterEventSlot(SessionListTimer, 1000, flags);
    Scheduler_RegisterEventSlot(CountdownTimer, 1000, flags);
    Scheduler_RegisterEventSlot(ImmediateTimer, 0, flags);
    Scheduler_RegisterEventSlot(RoundTimer, 1000, flags);
}
// !FUNC 0x00414a80 END

// !FUNC 0x00415ef0 BEGIN
void* CGame::CreateObject() {
    return new CGame;
}
// !FUNC 0x00415ef0 END

// !FUNC 0x00412590 BEGIN
uchar CGame::GetPlayerMidGameStatus(uchar slot) const {
    return slots[slot].pauseState;
}
// !FUNC 0x00412590 END

// !FUNC 0x00412a40 BEGIN
void CGame::SendPickup(uchar slot, uchar kind) {
    if (network) {
        WeaponMessage message = {NetEquipWeapon, slot, kind};
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412a40 END

// !FUNC 0x00412990 BEGIN
void CGame::SendSpecialPickup(uchar slot) {
    if (network) {
        PlayerMessage message = {NetSpecialPickup, slot};
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412990 END

// !FUNC 0x00412a80 BEGIN
void CGame::SendPickup(uchar slot, uchar kind, uchar itemSlot) {
    if (network) {
        PickupMessage message;
        message.type = NetPickup;
        message.slot = slot;
        message.itemSlot = itemSlot;
        message.kind = kind;
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412a80 END

// !FUNC 0x00412bf0 BEGIN
void CGame::SendRespawn(uchar slot, uchar direction, const CDSImage::Point* position) {
    if (network) {
        PlayerStateMessage message;
        message.type = NetRespawn;
        message.state = direction;
        message.slot = slot;
        message.x = static_cast<short>(position->x);
        message.y = static_cast<short>(position->y);
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412bf0 END

// !FUNC 0x004124a0 BEGIN
void CGame::SetLocalMidGameStatus(uchar status) {
    if (slots[localSlot].pauseState == status)
        return;
    slots[localSlot].pauseState = status;
    if (network) {
        PeerStateMessage message = {NetPauseState, localSlot, status};
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
    BroadcastEvent(GameEvent::PauseState, localSlot, status, 0);
}
// !FUNC 0x004124a0 END

// !FUNC 0x00412950 BEGIN
void CGame::SendSpecialPickupSpawn(const RECT* bounds) {
    if (network) {
        SpecialPickupSpawnMessage message;
        message.type = NetSpecialPickupSpawn;
        message.x = static_cast<short>(bounds->left);
        message.y = static_cast<short>(bounds->top);
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412950 END

// !FUNC 0x00412ac0 BEGIN
void CGame::SendPickupSpawn(uchar kind, uchar slot, const RECT* bounds) {
    if (network) {
        PickupSpawnMessage message;
        message.type = NetPickupSpawn;
        message.kind = kind;
        message.slot = slot;
        message.x = static_cast<short>(bounds->left);
        message.y = static_cast<short>(bounds->top);
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412ac0 END

// !FUNC 0x00412b10 BEGIN
void CGame::SendPlayerState(uchar slot, uchar state, const RECT* bounds) {
    if (network) {
        PlayerStateMessage message;
        message.type = NetInput;
        message.slot = slot;
        message.state = state;
        message.x = static_cast<short>(bounds->left);
        message.y = static_cast<short>(bounds->top);
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412b10 END

// !FUNC 0x00412c40 BEGIN
void CGame::SendReload(uchar slot) {
    if (network) {
        PlayerMessage message = {NetReload, slot};
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412c40 END

// !FUNC 0x00412b90 BEGIN
void CGame::SendPlayerHit(uchar slot, uchar owner, uchar direction, const CDSImage::Point* position) {
    if (network) {
        HitMessage message;
        message.type = NetHit;
        message.owner = owner;
        message.direction = direction;
        message.slot = slot;
        message.x = static_cast<short>(position->x);
        message.y = static_cast<short>(position->y);
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412b90 END

// !FUNC 0x004125b0 BEGIN
bool CGame::HasReachedDeathLimit(uchar slot) const {
    if (round.gameType == CBulanciConfigStore::DeathLimit && slot < GameSlot::PlayerCount)
        return players[slot].deathCount == static_cast<int>(round.scoreLimits[CBulanciConfigStore::DeathLimit]);
    return false;
}
// !FUNC 0x004125b0 END

// !FUNC 0x004128f0 BEGIN
bool CGame::IsLocalPlayerSlot(uchar slot) const {
    return players[slot].slot->playerId == config.playerId;
}
// !FUNC 0x004128f0 END

// !FUNC 0x00412720 BEGIN
void CGame::CGame_InitPlayerSlotFromDefaults(int index) {
    slots[index].firstLocalPlayer = config.firstLocalPlayer;
    slots[index].localPlayerCount = config.localPlayerCount;
    slots[index].version = config.version;
    slots[index].playerId = config.playerId;
}
// !FUNC 0x00412720 END

// !FUNC 0x00412760 BEGIN
uchar CGame::CGame_GetSlotProfileByte(uchar index) {
    return slots[index].version;
}
// !FUNC 0x00412760 END

// !FUNC 0x00412780 BEGIN
void CGame::PrepareLobbySlots() {
    if (playerCount == 1)
        round.weaponMode = CBulanciConfigStore::AllWeapons;
    for (uchar i = slotCount; i != 0; ) {
        if (CGame_GetSlotProfileByte(--i) < WeaponModeVersion) {
            config.supportsWeaponMode = false;
            return;
        }
    }
}
// !FUNC 0x00412780 END

// !FUNC 0x00412800 BEGIN
void CGame::OnPlayerDestroyed(uint playerId) {
    if (sessionState == Joining)
        return;
    for (uchar slot = 0; slot < slotCount; ++slot) {
        if (slots[slot].playerId == playerId)
            CDSSimpleException::CDSSimpleException_Throw(CDSException::PlayerLeft, GameText::PlayerLeft);
    }
}
// !FUNC 0x00412800 END

// !FUNC 0x00412da0 BEGIN
void CGame::NotifyCountdown(bool send) {
    BroadcastEvent(GameEvent::Countdown, countdownStep, 0, 0);
    if (network && send) {
        CountdownStepMessage message = {NetCountdown, countdownStep};
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412da0 END

// !FUNC 0x004125f0 BEGIN
bool CGame::AllSlotsHaveState(uchar state) const {
    bool mismatch = false;
    for (uchar slot = slotCount; slot--; ) {
        if (slots[slot].state != state) {
            mismatch = true;
            break;
        }
    }
    return !mismatch;
}
// !FUNC 0x004125f0 END

// !FUNC 0x00412550 BEGIN
uchar CGame::CGame_FindPlayerSlot(uchar player) {
    uchar slot = slotCount;
    uint playerId = players[player].slot->playerId;
    while (slot != 0) {
        --slot;
        if (slots[slot].playerId == playerId)
            return slot;
    }
    return 0;
}
// !FUNC 0x00412550 END

// !FUNC 0x00413120 BEGIN
int CGame::CGame_FindScheduledEventIndexByKey(uchar bonus, uchar player) {
    uint key = (bonus << 8) + player;
    for (int i = bonusTimers.size; i != 0; ) {
        --i;
        if (static_cast<ScheduledEvent*>(bonusTimers.entries[i])->userData == key)
            return i;
    }
    return -1;
}
// !FUNC 0x00413120 END

// !FUNC 0x00413160 BEGIN
uchar* CGame::CGame_GetControlBindingTable(uchar player) {
    return config.ProfileAt(players[player].profile)->keys;
}
// !FUNC 0x00413160 END

// !FUNC 0x00413840 BEGIN
bool CGame::CGame_RemoveScheduledEventByKey(uchar bonus, uchar player, uchar skipRemoval) {
    if (!skipRemoval) {
        int index = CGame_FindScheduledEventIndexByKey(bonus, player);
        if (index >= 0)
            bonusTimers.RemoveRange(index, 1);
        else
            return false;
    }
    return true;
}
// !FUNC 0x00413840 END

// !FUNC 0x00413880 BEGIN
CGame::ScheduledEvent* CGame::CGame_FindScheduledEventByKey(uchar bonus, uchar player) {
    int index = CGame_FindScheduledEventIndexByKey(bonus, player);
    return index >= 0 ? static_cast<ScheduledEvent*>(bonusTimers.entries[index]) : 0;
}
// !FUNC 0x00413880 END

// !FUNC 0x004138b0 BEGIN
void CGame::SendOpposingEvent(uchar bonus, uchar player, bool remote) {
    if (bonus <= GameBonus::UnlimitedAmmo && !CGame_RemoveScheduledEventByKey(bonus, player, remote))
        return;
    if (sessionState != Playing)
        return;
    if (!remote && network) {
        BonusMessage message = {NetEndBonus, bonus, player};
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
    CDSView* view = modalChild;
    if (view && view->GetObjectClassTable()->id == CGaming::ClassId)
        static_cast<CGaming*>(modalChild)->PostOpposingHudEvent(bonus, player, remote);
}
// !FUNC 0x004138b0 END

// !FUNC 0x00413b90 BEGIN
void CGame::SendChat(uchar color, const CDsString& text, IDSEventHandler* exclude) {
    BroadcastEvent(GameEvent::Chat, color, reinterpret_cast<uint>(&text), exclude);
    if (network) {
        ChatMessage message;
        message.type = NetChat;
        message.color = color;
        int length = text.Length();
        const wchar_t* data = text.c_str();
        uint bytes = (length + 1) * sizeof(wchar_t);
        memcpy(message.text, data, bytes);
        network->Send(DPID_ALLPLAYERS, &message, offsetof(ChatMessage, text) + bytes, DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00413b90 END

// !FUNC 0x004144f0 BEGIN
void CGame::DeferTeamScoreEvent(uchar bonus, uchar player, uint delayMs, bool remote) {
    if (!remote) {
        ScheduledEvent* event = Scheduler_RegisterEventSlot(EventSlot::Append, delayMs, EventSlot::TrackTime);
        uint index = event->index;
        Scheduler_GetEventSlot(index)->userData = (bonus << 8) + player;
        bonusTimers.Insert(event, 0, true);
    }
}
// !FUNC 0x004144f0 END

// !FUNC 0x00414550 BEGIN
void CGame::SendTeamScoreEvent(uchar bonus, uchar player, bool remote) {
    if (sessionState != Playing)
        return;
    if (bonus > GameBonus::UnlimitedAmmo) {
        if (bonus == GameBonus::Time) {
            if (player < 3)
                countdown += 15;
            else {
                int remaining = countdown - 15;
                countdown = static_cast<ushort>(remaining > 1 ? remaining : 1);
            }
        }
    } else {
        ScheduledEvent* event = CGame_FindScheduledEventByKey(bonus, player);
        if (event) {
            Scheduler_SetEventLastFireMs(event->index, EventSlot::Now);
            return;
        }
        DeferTeamScoreEvent(bonus, player, 20000, remote);
    }
    if (!remote && network) {
        BonusMessage message = {NetStartBonus, bonus, player};
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
    if (modalChild && modalChild->GetObjectClassTable()->id == CGaming::ClassId)
        static_cast<CGaming*>(modalChild)->PostTeamScoreHudEvent(bonus, player, remote);
}
// !FUNC 0x00414550 END

// !FUNC 0x00414c60 BEGIN
ClassRegEntry* CGame::GetObjectClassTable() {
    return &gameClass;
}
// !FUNC 0x00414c60 END

// !FUNC 0x00414c70 BEGIN
// !FUNC 0x00414c70 END

// !FUNC 0x00414c80 BEGIN
// !FUNC 0x00414c80 END

// !FUNC 0x00414ca0 BEGIN
CGame::~CGame() {
    TeardownNetworkSession();
}
// !FUNC 0x00414ca0 END

// !FUNC 0x00415220 BEGIN
void CGame::RebuildLevelList(const CDsString* names, int count) {
    levelNames.Clear();
    for (int i = 0; i < count; ++i)
        levelNames.Add(names[i], 0, true);
    selectedLevel = 0;
}
// !FUNC 0x00415220 END

// !FUNC 0x00412520 BEGIN
void CGame::BeginMessageBuffering() {
    if (network)
        bufferedMessages.SetSize(0);
    bufferingMessages = true;
}
// !FUNC 0x00412520 END

// !FUNC 0x004129c0 BEGIN
void CGame::StartCountdown() {
    countdown = static_cast<ushort>(config.round.scoreLimits[CBulanciConfigStore::TimeLimit]);
    Scheduler_ResumeSlot(RoundTimer, EventSlot::Now);
    static_cast<CGaming*>(modalChild)->ShowCountdown(countdown);
}
// !FUNC 0x004129c0 END

// !FUNC 0x00412fa0 BEGIN
void CGame::CollectPauseTimers(CDynPtrArray* entries) {
    if (!Scheduler_GetEventSlot(RoundTimer)->IsSuspended())
        PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(RoundTimer));
    if (!Scheduler_GetEventSlot(KeyboardTimer)->IsSuspended())
        PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(KeyboardTimer));
    for (int i = bonusTimers.size; i; )
        PauseEntry::Append(entries, PauseEntry::Timer, bonusTimers.entries[--i]);
}
// !FUNC 0x00412fa0 END

// !FUNC 0x00415f80 BEGIN
void CGame::DrainRecordedNetMessages() {
    bufferingMessages = false;
    if (network) {
        while (HasBufferedMessages()) {
            uint sender;
            uint length;
            bufferedMessages.ReadBytes(&sender, sizeof(sender));
            bufferedMessages.ReadBytes(&length, sizeof(length));
            bufferedMessages.ReadBytes(receiveBuffer.get(), length);
            CGame_ProcessNetMessage(sender, receiveBuffer.get(), length);
        }
        bufferedMessages.SetSize(0);
    }
}
// !FUNC 0x00415f80 END

// !FUNC 0x00415290 BEGIN
void CGame::CGame_ProcessNetMessage(uint sender, uchar* message, uint) {
    if (sender == DPID_SYSMSG) {
        struct SystemMessage {
            uint type, objectType, playerId;
        };
        const SystemMessage& event = *reinterpret_cast<const SystemMessage*>(message);
        switch (event.type) {
        case DPSYS_DESTROYPLAYERORGROUP:
            OnPlayerDestroyed(event.playerId);
            break;
        case DPSYS_SESSIONLOST:
            CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, DPERR_SESSIONLOST);
            break;
        case DPSYS_HOST:
            CDSSimpleException::CDSSimpleException_Throw(CDSException::PlayerLeft, GameText::PlayerLeft);
            break;
        }
        return;
    }

    const NetworkMessage& incoming = *reinterpret_cast<const NetworkMessage*>(message);
    switch (incoming.type) {
    case NetJoin: {
        if (config.firstLocalPlayer)
            break;
        const JoinMessage& request = incoming.join;
        const uchar& requested = request.playerCount;
        uchar packet[LobbyPacketSize];
        RosterMessage& roster = *reinterpret_cast<RosterMessage*>(packet);
        RosterHeader& reply = roster.header;
        memset(&reply, 0, sizeof(reply));
        reply.type = NetRoster;
        reply.recipient = sender;
        if (joinedPlayers + requested <= playerCount) {
            CDsString shared[SharedLevelCapacity];
            int count = 0;
            int remaining = request.levelCount;
            const char* source = request.levels;
            while (remaining--) {
                char path[LevelIdLength + 1];
                path[LevelIdLength] = 0;
                memcpy(path, source, LevelIdLength);
                CDsString name((CDsShortWideConversion(path)));
                const int available = levelNames.count;
                for (int i = 0; i < available; ++i) {
                    const CDsString& candidate = levelNames.entries[i];
                    if (!candidate.Compare(name)) {
                        shared[count++] = name;
                        break;
                    }
                }
                source += LevelIdLength;
            }
            if (count) {
                RebuildLevelList(shared, count);
                Slot* slot = &slots[slotCount++];
                slot->firstLocalPlayer = joinedPlayers;
                slot->localPlayerCount = requested;
                slot->version = request.version;
                slot->playerId = sender;
                for (uchar i = 0; i < requested; ++i)
                    players[joinedPlayers++].slot = slot;
                for (uchar i = 0; i < joinedPlayers; ++i) {
                    reply.versions[i] = players[i].slot->version;
                    reply.playerIds[i] = players[i].slot->playerId;
                }
                char* destination = roster.levels;
                for (int i = count; i--; ) {
                    memcpy(destination, CDsShortNarrowConversion(shared[i].c_str()).text, LevelIdLength);
                    destination += LevelIdLength;
                }
                reply.levelCount = count;
            } else {
                reply.playerIds[1] = NoSharedLevel;
            }
        } else if (sessionState == WaitingForPlayers) {
            reply.playerIds[1] = SessionFull;
        }
        reply.count = joinedPlayers;
        reply.limit = playerCount;
        reply.seed = seed;
        network->Send(DPID_ALLPLAYERS, packet, sizeof(reply) + reply.levelCount * LevelIdLength, DPSEND_GUARANTEED);
        if (joinedPlayers == playerCount && sessionState == WaitingForPlayers)
            IDSEventHandler::PostEventIfPresent(modalChild, CDSEventRecord::Command, CDSEventRecord::Accept, 0, 0);
        break;
    }
    case NetRoster: {
        const RosterHeader& reply = incoming.roster.header;
        if (sessionState == Joining) {
            if (reply.recipient != config.playerId)
                break;
            if (!reply.playerIds[0]) {
                switch (reply.playerIds[1]) {
                case SessionStarted:
                    CDSSimpleException::CDSSimpleException_Throw(CDSException::JoinRejected, GameText::GameAlreadyRunning);
                    break;
                case SessionFull:
                    CDSSimpleException::CDSSimpleException_Throw(CDSException::JoinRejected, GameText::TooManyLocalPlayers);
                    break;
                case NoSharedLevel:
                    CDSSimpleException::CDSSimpleException_Throw(CDSException::JoinRejected, GameText::NoCommonLevels);
                    break;
                }
            }
            sessionState = WaitingForPlayers;
        } else if (!reply.playerIds[0]) {
            break;
        }
        seed = reply.seed;
        playerCount = reply.limit;
        joinedPlayers = reply.count;
        slotCount = 0;
        uint lastPlayerId = 0;
        Slot* slot;
        for (uchar i = 0; i < joinedPlayers; ++i) {
            if (lastPlayerId != reply.playerIds[i]) {
                slot = &slots[slotCount++];
                slot->firstLocalPlayer = i;
                slot->localPlayerCount = 0;
                lastPlayerId = slot->playerId = reply.playerIds[i];
                slot->version = reply.versions[i];
                if (lastPlayerId == config.playerId)
                    config.firstLocalPlayer = i;
            }
            players[i].slot = slot;
            ++slot->localPlayerCount;
        }
        CDsString shared[SharedLevelCapacity];
        const char* source = incoming.roster.levels;
        for (int i = 0; i < reply.levelCount; ++i) {
            char path[LevelIdLength + 1];
            path[LevelIdLength] = 0;
            memcpy(path, source, LevelIdLength);
            shared[i].Assign(CDsShortWideConversion(path));
            source += LevelIdLength;
        }
        RebuildLevelList(shared, reply.levelCount);
        if (joinedPlayers == playerCount) {
            IDSEventHandler::PostEventIfPresent(modalChild, CDSEventRecord::Command, CDSEventRecord::Accept, 0, 0);
            if (!Scheduler_GetEventSlot(NetworkTimer)->IsSuspended())
                Scheduler_SuspendSlot(NetworkTimer);
        }
        break;
    }
    case NetColor: {
        const ColorMessage& color = incoming.color;
        players[color.player].color = color.color;
        NotifyPlayerColor(color.player, 0, false);
        break;
    }
    case NetRename: {
        const RenameMessage& rename = incoming.rename;
        players[rename.player].name.Assign(rename.name);
        NotifyPlayerName(rename.player, 0, false);
        break;
    }
    case NetGameType: {
        const GameTypeMessage& settings = incoming.gameType;
        round.gameType = settings.gameType;
        round.scoreLimits[round.gameType] = settings.value;
        NotifyGameType(0, false);
        break;
    }
    case NetWeaponMode:
        round.weaponMode = incoming.option.weaponMode;
        NotifyGameOption(0, false);
        break;
    case NetLevel: {
        const LevelMessage& selected = incoming.level;
        level.Assign(CDsShortWideConversion(selected.level));
        selectedLevel = 0;
        NotifySelectedLevel(0, false);
        break;
    }
    case NetChat: {
        const ChatMessage& chat = incoming.chat;
        CDsString text(chat.text);
        BroadcastEvent(GameEvent::Chat, chat.color, reinterpret_cast<uint>(&text), 0);
        break;
    }
    case NetCountdown:
        countdownStep = incoming.countdown.step;
        NotifyCountdown(false);
        break;
    case NetReady: {
        slots[incoming.peer.slot].state = incoming.peer.state;
        CDSView* child = modalChild;
        if (child && AllSlotsHaveState(incoming.peer.state))
            child->PostEvent(CDSEventRecord::Command, CDSEventRecord::Accept, 0, 0);
        break;
    }
    case NetProgress: {
        const RoundMessage& progress = incoming.progress;
        BroadcastEvent(GameEvent::Progress, progress.state, progress.value, 0);
        break;
    }
    case NetEquipWeapon:
        if (sessionState == Playing)
            static_cast<CGaming*>(modalChild)->EquipPlayerWeapon(incoming.weapon.slot, incoming.weapon.kind);
        break;
    case NetInput:
        if (sessionState == Playing) {
            const PlayerStateMessage& input = incoming.playerState;
            CDSImage::Point position(input.x, input.y);
            static_cast<CGaming*>(modalChild)->ReceivePlayerState(input.slot, input.state, position);
        }
        break;
    case NetFire:
        if (sessionState == Playing)
            static_cast<CGaming*>(modalChild)->OnRemotePrimaryAction(incoming.player.slot);
        break;
    case NetHit:
        if (sessionState == Playing) {
            const HitMessage& hit = incoming.hit;
            CDSImage::Point position(hit.x, hit.y);
            static_cast<CGaming*>(modalChild)->ResolvePlayerHit(hit.slot, hit.owner, hit.direction, &position, false);
        }
        break;
    case NetRespawn:
        if (sessionState == Playing) {
            const PlayerStateMessage& spawn = incoming.playerState;
            int position[2] = {spawn.x, spawn.y};
            static_cast<CGaming*>(modalChild)->OnRemoteRespawn(spawn.slot, spawn.state, position);
        }
        break;
    case NetReload:
        if (sessionState == Playing)
            static_cast<CGaming*>(modalChild)->OnRemoteReload(incoming.player.slot);
        break;
    case NetEndRound:
        if (sessionState == Playing)
            modalView->PostEvent(CDSEventRecord::Command,
                incoming.endRound.completed ? GameEvent::RoundComplete : GameEvent::AbortRound, 0, 0);
        break;
    case NetTime:
        if (sessionState == Playing) {
            countdown = incoming.time.seconds;
            static_cast<CGaming*>(modalChild)->ShowCountdown(countdown);
        }
        break;
    case NetSpecialPickupSpawn:
        if (sessionState == Playing) {
            const SpecialPickupSpawnMessage& spawn = incoming.specialPickup;
            CDSImage::Point position(spawn.x, spawn.y);
            static_cast<CGaming*>(modalChild)->PlaceSpecialPickup(position);
        }
        break;
    case NetSpecialPickup:
        if (sessionState == Playing)
            static_cast<CGaming*>(modalChild)->OnRemoteSpecialPickup(incoming.player.slot);
        break;
    case NetPickupSpawn:
        if (sessionState == Playing) {
            const PickupSpawnMessage& spawn = incoming.spawn;
            CDSImage::Point position(spawn.x, spawn.y);
            static_cast<CGaming*>(modalChild)->PlaceWorldPickup(spawn.kind, spawn.slot, position);
        }
        break;
    case NetPickup:
        if (sessionState == Playing)
            static_cast<CGaming*>(modalChild)->OnRemotePickup(
                incoming.pickup.slot, incoming.pickup.kind, incoming.pickup.itemSlot);
        break;
    case NetScript:
        if (sessionState == Playing && commStream) {
            const ScriptMessage& script = incoming.script;
            commStream->SetSize(0);
            commStream->WriteBytes(script.payload, script.size);
            commStream->Seek(0, IDSStream::SeekFromStart);
            static_cast<CGaming*>(modalChild)->ReceiveCustomScriptPayload(commStream);
        }
        break;
    case NetPauseState:
        if (sessionState == Playing) {
            slots[incoming.peer.slot].pauseState = incoming.peer.state;
            BroadcastEvent(GameEvent::PauseState, incoming.peer.slot, incoming.peer.state, 0);
        }
        break;
    case NetStartBonus:
        SendTeamScoreEvent(incoming.bonus.kind, incoming.bonus.player, true);
        break;
    case NetEndBonus:
        SendOpposingEvent(incoming.bonus.kind, incoming.bonus.player, true);
        break;
    }
}
// !FUNC 0x00415290 END

// !FUNC 0x00415f60 BEGIN
// !FUNC 0x00415f60 END

// !FUNC 0x00416030 BEGIN
void CGame::OnTimer(uint index) {
    try {
        if (index == KeyboardTimer) {
            Scheduler_SetEventLastFireMs(index, EventSlot::Now);
            if (!roundActive)
                return;
            CGaming* arena = static_cast<CGaming*>(modalChild);
            if (!arena)
                return;
            keyboard->CDirectKeyb_PollKeyboard();
            uchar player = config.firstLocalPlayer;
            for (uchar remaining = config.localPlayerCount; remaining--; ++player) {
                uchar* keys = CGame_GetControlBindingTable(player);
                for (uchar action = 0; action < CBulanciConfigStore::ActionCount; ++action) {
                    switch (keyboard->CDirectKeyb_GetKeyEdge(keys[action])) {
                    case CDirectKeyb::Pressed:
                        arena->DispatchPlayerAction(player, action, true);
                        break;
                    case CDirectKeyb::Released:
                        arena->DispatchPlayerAction(player, action, false);
                        break;
                    }
                }
            }
            return;
        }

        switch (index) {
        case NetworkTimer: {
            Scheduler_SetEventLastFireMs(NetworkTimer, EventSlot::Now);
            uint sender = 0;
            bool retry = true;
            while (retry) {
                uint length = receiveCapacity;
                HRESULT result = network->Receive(&sender, receiveBuffer.get(), &length);
                switch (result) {
                case DPERR_BUFFERTOOSMALL:
                    receiveBuffer.resize(length);
                    receiveCapacity = length;
                    break;
                case DP_OK:
                    if (bufferingMessages && sender != DPID_SYSMSG) {
                        uchar command = receiveBuffer.front();
                        if (command >= NetEquipWeapon && command <= NetPickup) {
                            bufferedMessages.WriteBytes(&sender, sizeof(sender));
                            bufferedMessages.WriteBytes(&length, sizeof(length));
                            bufferedMessages.WriteBytes(receiveBuffer.get(), length);
                            retry = false;
                            break;
                        }
                    }
                    CGame_ProcessNetMessage(sender, receiveBuffer.get(), length);
                    retry = false;
                    break;
                case DPERR_NOMESSAGES:
                    retry = false;
                    break;
                default:
                    CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, result);
                }
            }
            break;
        }
        case SessionListTimer: {
            Scheduler_SetEventLastFireMs(SessionListTimer, EventSlot::Now);
            CSessionList* sessions = static_cast<CSessionList*>(modalChild);
            CSessionItem* selected = sessions->CSessionList_GetPick();
            GUID instance;
            if (selected)
                instance = selected->sessionGuid;
            sessions->ClearSessions();
            HRESULT result = network->EnumSessions(CSessionList::AppendEnumSession, sessions);
            switch (result) {
            case DPERR_CONNECTING:
                sessions->SetStatus(gameTexts[GameText::Connecting]);
                break;
            case DP_OK:
                sessions->SetStatus(gameTexts[GameText::SearchingForGames]);
                break;
            default:
                CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, result);
            }
            if (!selected) {
                if (sessions->GetListBox()->Count())
                    sessions->GetListBox()->SetItemSelected(0, 1);
            } else {
                sessions->CSessionList_SelectBySessionGuid(instance);
            }
            break;
        }
        case CountdownTimer:
            Scheduler_SetEventLastFireMs(CountdownTimer, EventSlot::Now);
            if (++countdownStep < CGameCounter::StepCount)
                NotifyCountdown(true);
            else
                --countdownStep;
            break;
        case RoundTimer:
            static_cast<CGaming*>(modalChild)->ShowCountdown(countdown - 1);
            break;
        case BonusKeyTimer:
            bonusKeys[bonusKeyCount] = 0;
            for (uchar bonus = 0; bonus < GameBonus::Time; ++bonus) {
                if (!strcmp(bonusKeys + 1, bonusKeySequences[bonus])) {
                    SendTeamScoreEvent(bonus, bonusKeys[0] - '1', false);
                    break;
                }
            }
            bonusKeyCount = 0;
            Scheduler_SuspendSlot(BonusKeyTimer);
            break;
        default: {
            uint data = Scheduler_GetEventSlot(index)->userData;
            uchar bonus = static_cast<uchar>(data >> 8);
            SendOpposingEvent(bonus, static_cast<uchar>(data), false);
            break;
        }
        }
    } catch (CDSException* error) {
        if (pendingException)
            error->ReleaseObject();
        else
            pendingException = error;
        IDSEventHandler::PostEventIfPresent(modalChild, CDSEventRecord::Command, GameEvent::PendingException, 0, 0);
    }
}
// !FUNC 0x00416030 END

// !FUNC 0x0043ca40 BEGIN
// !FUNC 0x0043ca40 END

// !FUNC 0x004137b0 BEGIN
void CGame::ShowConnectingDialog() {
    CMsgDialog dialog(gameTexts[GameText::WaitingForPlayers], CMsgDialog::CancelButton);
    DoModalChild(&dialog, true);
}
// !FUNC 0x004137b0 END

// !FUNC 0x00413030 BEGIN
ushort CGame::DoModalChild(CDSView* child, bool processNetwork) {
    if (processNetwork && network)
        Scheduler_ResumeSlot(NetworkTimer, EventSlot::Now);
    modalChild = child;
    ushort result = child->CDSView_DoModal(app);
    modalChild = 0;
    if (processNetwork && !Scheduler_GetEventSlot(NetworkTimer)->IsSuspended())
        Scheduler_SuspendSlot(NetworkTimer);
    switch (result) {
    case CDSEventRecord::Quit:
        CDSSimpleException::CDSSimpleException_Throw(CDSException::Quit, GameText::Empty);
        break;
    case CDSEventRecord::Cancel:
        CDSSimpleException::CDSSimpleException_Throw(CDSException::Cancelled, GameText::OperationCancelled);
    case GameEvent::PendingException:
        ThrowPendingException();
    }
    return result;
}
// !FUNC 0x00413030 END

// !FUNC 0x00413ce0 BEGIN
void CGame::CGame_StartGame() {
    try {
        selectedLevel = 0;
        bonusKeyCount = 0;
        int binding = FirstBindingIndex();
        int first = config.firstLocalPlayer;
        for (uchar i = 0; i < config.localPlayerCount; ++i) {
            config.bindings[binding].name = players[first + i].name;
            config.bindings[binding].color = players[first + i].color;
            ++binding;
        }
        if (playerCount != 1)
            config.round.weaponMode = round.weaponMode;
        config.round.scoreLimits[round.gameType] = round.scoreLimits[round.gameType];
        config.round.gameType = round.gameType;
        config.levelName = level;
        for (int i = slotCount; i--; )
            slots[i].roundProgress = 0;
        for (int i = playerCount; i--; ) {
            players[i].score = 0;
            players[i].deathCount = 0;
            players[i].eliminationOrder = GameSlot::PlayerCount;
        }
        nextEliminationOrder = 0;
        if (!config.firstLocalPlayer && network) {
            RoundMessage message;
            message.type = NetProgress;
            message.state = GamePeer::LoadingLevel;
            message.value = 0;
            network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
        }

        CGaming arena(this);
        bool attached = false;
        bool observing = false;
        bool counting = false;
        CGameCounter counter(arena.GetPreface());
        try {
            keyboard = new CDirectKeyb;
            app->CDSView_AddChild(&counter, 0);
            attached = true;
            app->FrameBody();
            arena.LoadLevelMusic();
            sessionState = WaitingForLevel;
            if (network) {
                slots[localSlot].state = GamePeer::LevelReady;
                PeerStateMessage ready = {NetReady, localSlot, GamePeer::LevelReady};
                network->Send(DPID_ALLPLAYERS, &ready, sizeof(ready), DPSEND_GUARANTEED);
                if (!AllSlotsHaveState(GamePeer::LevelReady))
                    ShowConnectingDialog();
            }
            AddObserver(&counter);
            observing = true;
            sessionState = CountingDown;
            countdownStep = 0xff;
            if (!config.firstLocalPlayer) {
                Scheduler_ResumeSlot(CountdownTimer, EventSlot::Now);
                counting = true;
            }
            DoModalChild(&counter, true);
            if (counting) {
                counting = false;
                Scheduler_SuspendSlot(CountdownTimer);
            }
            observing = false;
            RemoveObserver(&counter);
            attached = false;
            app->DetachChild(&counter);
        } catch (CDSException*) {
            if (counting)
                Scheduler_SuspendSlot(CountdownTimer);
            if (observing)
                RemoveObserver(&counter);
            if (attached)
                app->DetachChild(&counter);
            if (keyboard) {
                keyboard->ReleaseObject();
                keyboard = 0;
            }
            throw;
        }

        sessionState = Playing;
        roundActive = true;
        bool watchingArena = false;
        try {
            Scheduler_ResumeSlot(KeyboardTimer, EventSlot::Now);
            AddObserver(&arena);
            watchingArena = true;
            DoModalChild(&arena, true);
            watchingArena = false;
            RemoveObserver(&arena);
            if (!Scheduler_GetEventSlot(KeyboardTimer)->IsSuspended())
                Scheduler_SuspendSlot(KeyboardTimer);
            keyboard->ReleaseObject();
            keyboard = 0;
        } catch (CDSException*) {
            if (!Scheduler_IsSlotSuspended(BonusKeyTimer))
                Scheduler_SuspendSlot(BonusKeyTimer);
            if (watchingArena)
                RemoveObserver(&arena);
            if (keyboard) {
                if (!Scheduler_IsSlotSuspended(KeyboardTimer))
                    Scheduler_SuspendSlot(KeyboardTimer);
                keyboard->ReleaseObject();
                keyboard = 0;
            }
            throw;
        }
        ResetForLobby();
    } catch (CDSException*) {
        ResetForLobby();
        throw;
    }
}
// !FUNC 0x00413ce0 END

// !FUNC 0x00414170 BEGIN
void CGame::PickSession(GUID& session) {
    CSessionList dialog;
    Scheduler_ResumeSlot(SessionListTimer, EventSlot::Now);
    try {
        DoModalChild(&dialog, false);
        Scheduler_SuspendSlot(SessionListTimer);
    } catch (CDSException*) {
        Scheduler_SuspendSlot(SessionListTimer);
        throw;
    }
    CSessionItem* selected = dialog.CSessionList_GetPick();
    session = selected->sessionGuid;
}
// !FUNC 0x00414170 END

// !FUNC 0x00414280 BEGIN
CScoreItem* CGame::CGame_GetOrCreateLevelScore() {
    CBulanciConfigStore::Level* entry = FindResourceByName(level);
    CLevelScore* scores = FindLevelScore();
    if (!scores) {
        scores = new CLevelScore;
        scores->levelName = entry->name;
        config.levelScores.Append(scores);
    }
    int deaths = players[0].deathCount;
    int kills = players[0].score;
    return scores->AddPlayerScore(GetPlayerName(0), kills, deaths);
}
// !FUNC 0x00414280 END

// !FUNC 0x00413940 BEGIN
CLevelScore* CGame::FindLevelScore() {
    CBulanciConfigStore::Level* entry = FindResourceByName(level);
    CLevelScore* score = static_cast<CLevelScore*>(config.levelScores.GetFirst());
    while (score && entry->name.Compare(score->levelName))
        score = static_cast<CLevelScore*>(config.levelScores.GetNext(score));
    return score;
}
// !FUNC 0x00413940 END

// !FUNC 0x00414790 BEGIN
void CGame::ShowLobby() {
    PrepareLobbySlots();
    CStartGame2 lobby(this);
    bool observing = false;
    try {
        AddObserver(&lobby);
        observing = true;
        SyncLobbySettings();
        DoModalChild(&lobby, true);
        observing = false;
        RemoveObserver(&lobby);
    } catch (CDSException*) {
        if (observing)
            RemoveObserver(&lobby);
        throw;
    }
}
// !FUNC 0x00414790 END

// !FUNC 0x00412850 BEGIN
void CGame::CopyScoreBlockToSlot(uchar slot, uint score, const uint* scoreBySlot) {
    if (slot < GameSlot::PlayerCount) {
        players[slot].score = score;
        for (int i = 0; i < GameSlot::PlayerCount; ++i)
            players[slot].scoreBySlot[i] = scoreBySlot[i];
    }
}
// !FUNC 0x00412850 END

// !FUNC 0x00413510 BEGIN
void CGame::ResetForLobby() {
    sessionState = Inactive;
    receiveCapacity = 0;
    receiveBuffer.clear();
    roundActive = false;
    config.supportsWeaponMode = true;
    selectedLevel = 0;
    ClearSchedulerChildren();
    TeardownNetworkSession();
}
// !FUNC 0x00413510 END

// !FUNC 0x004130e0 BEGIN
void CGame::ClearSchedulerChildren() {
    for (int i = bonusTimers.size; i; ) {
        ScheduledEvent* event = static_cast<ScheduledEvent*>(bonusTimers.entries[--i]);
        Scheduler_FreeSlotIfLive(event->index);
    }
    bonusTimers.Clear();
}
// !FUNC 0x004130e0 END

// !FUNC 0x00412460 BEGIN
void CGame::TeardownNetworkSession() {
    if (network) {
        network->ReleaseObject();
        network = 0;
    }
    bufferedMessages.Close();
}
// !FUNC 0x00412460 END

// !FUNC 0x00414770 BEGIN
// !FUNC 0x00414770 END

// !FUNC 0x00414910 BEGIN
// !FUNC 0x00414910 END

// !FUNC 0x00407e10 BEGIN
// !FUNC 0x00407e10 END

// !FUNC 0x00413180 BEGIN
void CGame::EndRound(bool notify, ushort command) {
    for (uint i = 0; i < TimerCount; ++i) {
        if (!Scheduler_GetEventSlot(i)->IsSuspended())
            Scheduler_SuspendSlot(i);
    }
    roundActive = false;
    app->ClearKeyBlocks();
    if (network && notify) {
        EndRoundMessage message = {NetEndRound, static_cast<uchar>(command == GameEvent::RoundComplete)};
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00413180 END

// !FUNC 0x00412a00 BEGIN
void CGame::SendCountdown(ushort seconds) {
    countdown = seconds;
    if (network) {
        CountdownMessage message;
        message.type = NetTime;
        message.seconds = seconds;
        network->Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
}
// !FUNC 0x00412a00 END

