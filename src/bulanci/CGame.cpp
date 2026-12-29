#include "CDSApp.h"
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
#include "CDSException.h"
#include "CMsgDialog.h"
#include "CDSSimpleException.h"
#include "CLevelScore.h"
#include "CDSDirectPlay.h"
#include "CDSDirectXException.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CGaming.h"
#include "CWeapon.h"
#include "IDSStream.h"
#include <limits.h>
#include <new>
#include <stddef.h>
#include <string.h>

namespace {
    inline bool IsTimedBonus(GameBonus::Kind bonus) {
        return bonus <= GameBonus::UnlimitedAmmo;
    }

    enum { PollIntervalMs = 1, SecondMs = 1000, MinuteMs = 60 * SecondMs };
    enum { TrainingSeconds = 150, TimeBonusSeconds = 15, BonusDurationMs = 20 * SecondMs, BonusKeyDelayMs = 400 };
    enum JoinError : DWORD { SessionStarted, TooManyLocalPlayers, NoSharedLevel };
    enum {
        ComputerNameCapacity = 35, LevelGuidLength = 36, SharedLevelCapacity = 512,
        LobbyPacketSize = 16384, PacketSize = 4096
    };
    enum NetCommand : uchar {
        NetJoin = 0,
        NetRoster = 1,
        NetRename = 2,
        NetColor = 3,
        NetGameType = 4,
        NetLevel = 5,
        NetChat = 6,
        NetCountdownStep = 7,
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
        NetRoundTime = 18,
        NetShotgunSpawn = 19,
        NetShotgunPickup = 20,
        NetScript = 21,
        NetStartBonus = 22,
        NetEndBonus = 23,
        NetPickupSpawn = 24,
        NetPickup = 25,
        NetWeaponMode = 100
    };

#pragma pack(push, 1)
    struct JoinHeader {
        NetCommand type;
        uchar version, localPlayerCount;
        int levelCount;
        char computerName[ComputerNameCapacity];
    };
    struct RosterHeader {
        NetCommand type;
        DPID recipient;
        uchar playerCount, joinedPlayers;
        uchar versions[GameSlot::PlayerCount];
        union {
            DPID playerIds[GameSlot::PlayerCount];
            struct {
                DPID host;
                JoinError reason;
            } rejection;
        };
        uint seed;
        int levelCount;

        bool Rejected() const { return rejection.host == 0; }
    };
    template<class Header>
    struct LevelListMessage {
        Header header;
        char levelGuids[LobbyPacketSize - sizeof(Header)];

        DWORD ByteLength() const { return sizeof(Header) + header.levelCount * LevelGuidLength; }
    };
    typedef LevelListMessage<JoinHeader> JoinMessage;
    typedef LevelListMessage<RosterHeader> RosterMessage;
    struct PlayerMessage {
        NetCommand type;
        uchar slot;
    };
    struct WeaponMessage {
        NetCommand type;
        uchar slot;
        CWeapon::Kind kind;
    };
    struct PickupMessage {
        NetCommand type;
        uchar itemSlot;
        CWeapon::Kind kind;
        uchar player;
    };
    struct ReadyMessage {
        NetCommand type;
        uchar peer;
        GamePeer::State state;
    };
    struct PauseMessage {
        NetCommand type;
        uchar peer;
        bool paused;
    };
    struct BonusMessage {
        NetCommand type;
        GameBonus::Kind kind;
        uchar player;
    };
    struct CountdownStepMessage {
        NetCommand type;
        uchar step;
    };
    struct EndRoundMessage {
        NetCommand type;
        bool completed;
    };
    struct ColorMessage {
        NetCommand type;
        uchar player, color;
    };
    struct GameTypeMessage {
        NetCommand type;
        CBulanciConfigStore::GameType gameType;
        uint value;
    };
    struct ProgressMessage {
        NetCommand type;
        GamePeer::State state;
        uint value;
    };
    struct WeaponModeMessage {
        NetCommand type;
        CBulanciConfigStore::WeaponMode mode;
    };
    struct PlayerTextMessage {
        NetCommand type;
        uchar player;
        wchar_t text[(PacketSize - sizeof(NetCommand) - sizeof(uchar)) / sizeof(wchar_t)];

        DWORD SetText(NetCommand command, uchar slot, const CDsString& value) {
            type = command;
            player = slot;
            int length = value.Length();
            const wchar_t* data = value.c_str();
            DWORD bytes = (length + 1) * sizeof(wchar_t);
            memcpy(text, data, bytes);
            return offsetof(PlayerTextMessage, text) + bytes;
        }
    };
    struct RoundTimeMessage {
        NetCommand type;
        ushort seconds;
    };
    struct LevelMessage {
        NetCommand type;
        char guid[LevelGuidLength + 1];
        void SetLevel(const char* source) {
            char* destination = guid;
            while ((*destination++ = *source++) != 0) {}
        }
    };
    struct NetworkPosition {
        short x, y;

        void Set(int left, int top) {
            x = static_cast<short>(left);
            y = static_cast<short>(top);
        }

        void Set(const CDSImage::Point& position) { Set(position.x, position.y); }
        void Set(const RECT& bounds) { Set(bounds.left, bounds.top); }

        CDSImage::Point ToPoint() const { return CDSImage::Point(x, y); }
    };
    struct ShotgunSpawnMessage {
        NetCommand type;
        NetworkPosition position;
    };
    struct PickupSpawnMessage {
        NetCommand type;
        CWeapon::Kind kind;
        uchar itemSlot;
        NetworkPosition position;
    };
    struct PlayerStateMessage {
        NetCommand type;
        uchar slot, state;
        NetworkPosition position;
    };
    struct RespawnMessage {
        NetCommand type;
        uchar slot, direction;
        NetworkPosition position;
    };
    struct HitMessage {
        NetCommand type;
        uchar victim, attacker, flags;
        NetworkPosition position;
    };
    struct ScriptMessage {
        NetCommand type;
        ushort size;
        uchar payload[PacketSize - sizeof(NetCommand) - sizeof(ushort)];

        DWORD ByteLength() const { return offsetof(ScriptMessage, payload) + size; }
    };
    union NetworkMessage {
        NetCommand type;
        DPMSG_GENERIC system;
        DPMSG_DESTROYPLAYERORGROUP destroyed;
        JoinMessage join;
        RosterMessage roster;
        ColorMessage color;
        PlayerTextMessage playerText;
        GameTypeMessage gameType;
        WeaponModeMessage weaponMode;
        LevelMessage level;
        CountdownStepMessage countdown;
        ReadyMessage ready;
        PauseMessage pause;
        ProgressMessage progress;
        WeaponMessage weapon;
        PlayerStateMessage playerState;
        RespawnMessage respawn;
        PlayerMessage player;
        HitMessage hit;
        EndRoundMessage endRound;
        RoundTimeMessage roundTime;
        ShotgunSpawnMessage shotgun;
        PickupSpawnMessage spawn;
        PickupMessage pickup;
        ScriptMessage script;
        BonusMessage bonus;
    };
#pragma pack(pop)

    C_ASSERT(sizeof(NetCommand) == 1);
    C_ASSERT(sizeof(JoinError) == sizeof(DPID));
    C_ASSERT(sizeof(NetworkMessage) == LobbyPacketSize);
    C_ASSERT(sizeof(PlayerMessage) == 2);
    C_ASSERT(sizeof(WeaponMessage) == 3);
    C_ASSERT(sizeof(PickupMessage) == 4);
    C_ASSERT(sizeof(ReadyMessage) == 3);
    C_ASSERT(sizeof(PauseMessage) == 3);
    C_ASSERT(sizeof(BonusMessage) == 3);
    C_ASSERT(sizeof(CountdownStepMessage) == 2);
    C_ASSERT(sizeof(EndRoundMessage) == 2);
    C_ASSERT(sizeof(ColorMessage) == 3);
    C_ASSERT(sizeof(ProgressMessage) == 6);
    C_ASSERT(sizeof(GameTypeMessage) == 6);
    C_ASSERT(sizeof(WeaponModeMessage) == 2);
    C_ASSERT(sizeof(LevelMessage) == 38);
    C_ASSERT(sizeof(PlayerTextMessage) == 4096);
    C_ASSERT(sizeof(JoinMessage) == 0x4000);
    C_ASSERT(sizeof(JoinHeader) == 42);
    C_ASSERT(sizeof(RosterHeader) == 35);
    C_ASSERT(sizeof(RosterMessage) == LobbyPacketSize);
    C_ASSERT(sizeof(NetworkPosition) == 4);
    C_ASSERT(sizeof(PickupSpawnMessage) == 7);
    C_ASSERT(sizeof(ShotgunSpawnMessage) == 5);
    C_ASSERT(sizeof(RespawnMessage) == 7);
    C_ASSERT(sizeof(HitMessage) == 8);
    C_ASSERT(sizeof(RoundTimeMessage) == 3);
    C_ASSERT(sizeof(PlayerStateMessage) == 7);
    C_ASSERT(sizeof(ScriptMessage) == 4096);

    struct LevelGuidText {
        char text[LevelGuidLength + 1];

        explicit LevelGuidText(const char* field) {
            text[LevelGuidLength] = 0;
            memcpy(text, field, LevelGuidLength);
        }
    };
}

static const GUID bulanciApplicationGuid = {
    0x739ecd1d,
    0x7ddc,
    0x4116,
    { 0x84, 0x44, 0x38, 0xf6, 0x77, 0xcb, 0x32, 0x9f }
};
static const uchar maxAmmoForKind[CWeapon::KindCount] = { 5, 4, 4, 1, 4, 2 };

static uint basePlayerPalette[CDSRasterBlit::MaxPaletteEntries] = {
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

static uint playerTints[] = {
    0x00088d00, 0x00cf5757, 0x009c7157, 0x00d73308, 0x00b3a900,
    0x00bb64bb, 0x007b7bc0, CGame::VampireTint, 0x00888888
};
static const char* bonusKeySequences[] = { "442", "232", "324" };
C_ASSERT(_countof(bonusKeySequences) == GameBonus::UnlimitedAmmo + 1);

ClassRegEntry CGame::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CGame::updatedLink(&classInfo, &IDSUpdated::interfaceInfo,
    CastClassInterface<CGame, IDSUpdated>);

CDSInterfaceLink CGame::subjectLink(&classInfo, &IDSSubject::interfaceInfo,
    CastClassInterface<CGame, IDSSubject>);

uchar CGame::GetMaxAmmoForKind(uchar kind) const {
    return maxAmmoForKind[kind];
}

CBulanciConfigStore::GameType CGame::GetModeAndScoreLimit(uint& limit) const {
    limit = round.scoreLimits[round.gameType];
    return round.gameType;
}

void CGame::SetPlayerDeathCount(uchar slot, int deaths) {
    if (slot < GameSlot::PlayerCount) {
        players[slot].deathCount = deaths;
        if (round.gameType == CBulanciConfigStore::DeathLimit && DeathLimit() == deaths)
            players[slot].eliminationOrder = nextEliminationOrder++;
    }
}

void CGame::ThrowPendingException() {
    CDSException* exception = pendingException;
    pendingException = 0;
    throw exception;
}

inline CGaming* CGame::CurrentArena() const {
    return static_cast<CGaming*>(modalChild);
}

inline bool CGame::IsArenaOpen() const {
    CDSView* view = modalChild;
    return view && view->GetObjectClassTable()->id == CGaming::ClassId;
}

uchar CGame::FirstBindingIndex() const {
    switch (config.localPlayerCount) {
    case 2:
        return CBulanciConfigStore::Pair;
    case 3:
        return CBulanciConfigStore::Trio;
    default:
        return CBulanciConfigStore::Solo;
    }
}

void CGame::LoadLocalPlayerBindings() {
    int player = config.firstLocalPlayer;
    localPeer = peerCount;
    GamePeer* local = 0;
    while (localPeer--) {
        if (peers[localPeer].playerId == config.playerId) {
            local = &peers[localPeer];
            break;
        }
    }
    for (int i = 0; i < GameSlot::PlayerCount; ++i)
        players[i].color = 0;
    int binding = FirstBindingIndex();
    for (int i = 0; i < config.localPlayerCount; ++i) {
        players[player].peer = local;
        players[player].name = config.bindings[binding].name;
        players[player].color = config.bindings[binding].color;
        players[player].profile = config.bindings[binding].profile;
        ++binding;
        ++player;
    }
    if (playerCount == 1) {
        round.gameType = CBulanciConfigStore::TimeLimit;
        round.scoreLimits[CBulanciConfigStore::TimeLimit] = TrainingSeconds;
        round.weaponMode = CBulanciConfigStore::AllWeapons;
    } else {
        round = config.round;
    }
    selectedLevel = 0;
    if (!levelGuid.Length() && levelGuids.count > 0)
        levelGuid = levelGuids.entries[0];
    for (int i = 0; i < peerCount; ++i)
        peers[i].state = GamePeer::InLobby;
}

bool CGame::AppendKeyToInputBuffer(uchar key, bool pressed) {
    if (!roundActive)
        return false;
    if (modalChild && pressed && key >= VK_F5 && key <= VK_F8 && bonusKeyCount + 1 < _countof(bonusKeys)) {
        bonusKeys[bonusKeyCount] = '1' + (key - VK_F5);
        ++bonusKeyCount;
        if (IsSlotSuspended(BonusKeyTimer))
            ResumeSlot(BonusKeyTimer, EventSlot::Now);
        else
            SetEventLastFireMs(BonusKeyTimer, EventSlot::Now);
        return true;
    }
    return false;
}

void CGame::SyncLobbySettings() {
    uchar first = config.firstLocalPlayer;
    uchar end = first + config.localPlayerCount;
    for (uchar player = first; player < end; ++player) {
        NotifyPlayerColor(player, 0, true);
        NotifyPlayerName(player, 0, true);
    }
    if (IsHost()) {
        NotifyGameType(0, true);
        NotifySelectedLevel(0, true);
        NotifyWeaponMode(0, true);
    }
}

template<class Message>
inline void CGame::BroadcastPacket(const Message& packet) {
    network->Send(DPID_ALLPLAYERS, &packet, packet.ByteLength(), DPSEND_GUARANTEED);
}

void CGame::OpenNetworkSession() {
    try {
        selectedLevel = 0;
        wchar_t computer[ComputerNameCapacity];
        DWORD length = ComputerNameCapacity;
        if (!GetComputerNameW(computer, &length))
            CDSApiException::ThrowLastError();
        _wcslwr(computer);
        config.localPlayerCount = config.lobby.localCountIndex + 1;
        config.playerId = 0;
        bufferingMessages = false;
        playerCount = 0;
        joinedPlayers = 0;
        peerCount = 0;
        for (int i = 0; i < GameSlot::PlayerCount; ++i) {
            peers[i].paused = false;
            players[i].killsByVictim[0] = 0;
            players[i].killsByVictim[1] = 0;
            players[i].killsByVictim[2] = 0;
            players[i].killsByVictim[3] = 0;
        }
        if (config.lobby.sessionMode == CBulanciConfigStore::CreateGame) {
            playerCount = config.lobby.playerCountIndex + 1;
            config.firstLocalPlayer = 0;
            levelGuids.Clear();
            int count = config.levels.size;
            for (int i = 0; i < count; ++i) {
                CBulanciConfigStore::Level* entry = config.LevelAt(i);
                levelGuids.Add(entry->guid, 0, true);
            }
            InitPeerFromConfig(0);
            ++peerCount;
            seed = CDSApp::GetElapsedTime();
            if (config.localPlayerCount < playerCount) {
                network = new CDSDirectPlay;
                switch (config.lobby.provider) {
                case CBulanciConfigStore::TcpIp:
                    network->ConnectLobby(DPSPGUID_TCPIP, bulanciApplicationGuid);
                    break;
                case CBulanciConfigStore::Ipx:
                    network->ConnectLobby(DPSPGUID_IPX, bulanciApplicationGuid);
                    break;
                default:
                    CDSSimpleException::Throw(CDSException::Cancelled, GameText::OperationCancelled);
                }
                network->HostSession(reinterpret_cast<LPSTR>(computer));
                sessionState = WaitingForPlayers;
                config.playerId = peers[0].playerId = network->LocalPlayerId();
                for (uchar i = 0; i < config.localPlayerCount; ++i)
                    players[i].peer = &peers[0];
                joinedPlayers = config.localPlayerCount;
                ShowConnectingDialog();
            }
        } else {
            config.firstLocalPlayer = GameSlot::None;
            network = new CDSDirectPlay;
            switch (config.lobby.provider) {
            case CBulanciConfigStore::TcpIp: {
                CDsString host;
                CTcpIpConfig dialog;
                DoModalChild(&dialog, false);
                dialog.CDSView::SaveViewData(&host);
                network->ConnectTCP(
                    DPSPGUID_TCPIP, bulanciApplicationGuid, reinterpret_cast<LPCSTR>(host.c_str()), 0);
                break;
            }
            case CBulanciConfigStore::Ipx:
                network->ConnectLobby(DPSPGUID_IPX, bulanciApplicationGuid);
                break;
            default:
                CDSSimpleException::Throw(CDSException::Cancelled, GameText::OperationCancelled);
            }
            GUID instance;
            PickSession(instance);
            sessionState = Joining;
            network->JoinSession(instance);
            config.playerId = network->LocalPlayerId();
            uchar packet[sizeof(JoinMessage)];
            JoinMessage* message = new (packet) JoinMessage;
            message->header.type = NetJoin;
            message->header.localPlayerCount = config.localPlayerCount;
            message->header.version = config.version;
            message->header.levelCount = config.levels.size;
            char* destination = message->levelGuids;
            for (int i = config.levels.size; i--;) {
                CBulanciConfigStore::Level* entry = config.LevelAt(i);
                memcpy(destination, CDsShortNarrowConversion(entry->guid.c_str()).text, LevelGuidLength);
                destination += LevelGuidLength;
            }
            BroadcastPacket(*message);
            ShowConnectingDialog();
        }
        if (network)
            bufferedMessages.InitBackingBuffer(2 * PacketSize, PacketSize);
        LoadLocalPlayerBindings();
        sessionState = Configuring;
        ShowLobby();
    } catch (CDSException*) {
        ResetForLobby();
        throw;
    }
}

int CGame::GetPlayerScoreForMode(uchar slot) const {
    switch (round.gameType) {
    case CBulanciConfigStore::ScoreLimit:
        return players[slot].kills;
    case CBulanciConfigStore::TimeLimit:
        return players[slot].kills - players[slot].deathCount;
    default:
        return round.scoreLimits[CBulanciConfigStore::DeathLimit] - players[slot].deathCount;
    }
}

int CGame::GetPlayerScoreForRanking(uchar slot) const {
    int score = GetPlayerScoreForMode(slot);
    if (round.gameType == CBulanciConfigStore::DeathLimit && !score)
        score = players[slot].eliminationOrder - Player::NotEliminated;
    return score;
}

void CGame::SetCommStream(IDSStream* stream) {
    stream->AddRef();
    commStream.Reset(stream);
}

uchar CGame::GetPlayerColor(uchar slot) const {
    return players[slot].color;
}

const CDsString& CGame::GetPlayerName(uchar slot) const {
    return players[slot].name;
}

void CGame::SendPlayerFire(uchar slot) {
    if (network) {
        PlayerMessage message = { NetFire, slot };
        network->Broadcast(message);
    }
}

void CGame::SendCustomScriptPayload(IDSStream* stream) {
    if (network) {
        ScriptMessage message;
        message.type = NetScript;
        message.size = static_cast<ushort>(stream->GetSize());
        stream->Seek(0, IDSStream::SeekFromStart);
        stream->ReadBytes(message.payload, message.size);
        BroadcastPacket(message);
    }
}

void CGame::NotifyPlayerColor(uchar player, IDSEventHandler* except, bool send) {
    BroadcastEvent(GameEvent::PlayerColor, player, 0, except);
    if (network && send) {
        ColorMessage message;
        message.type = NetColor;
        message.player = player;
        message.color = players[player].color;
        network->Broadcast(message);
    }
}

void CGame::NotifyGameType(IDSEventHandler* except, bool send) {
    BroadcastEvent(GameEvent::GameType, 0, 0, except);
    if (network && send) {
        GameTypeMessage message;
        message.type = NetGameType;
        message.value = round.scoreLimits[round.gameType];
        message.gameType = round.gameType;
        network->Broadcast(message);
    }
}

void CGame::NotifyWeaponMode(IDSEventHandler* except, bool send) {
    BroadcastEvent(GameEvent::WeaponMode, 0, 0, except);
    if (network && send && config.supportsWeaponMode) {
        WeaponModeMessage message;
        message.type = NetWeaponMode;
        message.mode = round.weaponMode;
        network->Broadcast(message);
    }
}

void CGame::SetPlayerColor(uchar player, uchar color, IDSEventHandler* except) {
    if (players[player].color != color) {
        players[player].color = color;
        NotifyPlayerColor(player, except, true);
    }
}

void CGame::SetGameType(CBulanciConfigStore::GameType gameType, uint value, IDSEventHandler* except) {
    if (round.gameType != gameType || round.scoreLimits[gameType] != value) {
        round.gameType = gameType;
        round.scoreLimits[gameType] = value;
        NotifyGameType(except, true);
    }
}

void CGame::SetWeaponMode(CBulanciConfigStore::WeaponMode mode, IDSEventHandler* except) {
    if (round.weaponMode != mode) {
        round.weaponMode = mode;
        NotifyWeaponMode(except, true);
    }
}

void CGame::NotifyPlayerName(uchar player, IDSEventHandler* except, bool send) {
    BroadcastEvent(GameEvent::PlayerName, player, 0, except);
    if (network && send) {
        PlayerTextMessage message;
        DWORD bytes = message.SetText(NetRename, player, players[player].name);
        network->Send(DPID_ALLPLAYERS, &message, bytes, DPSEND_GUARANTEED);
    }
}

void CGame::SetPlayerName(uchar player, CDsString name, IDSEventHandler* except) {
    if (players[player].name.Compare(name)) {
        players[player].name = name;
        NotifyPlayerName(player, except, true);
    }
}

void CGame::NotifySelectedLevel(IDSEventHandler* except, bool send) {
    BroadcastEvent(GameEvent::Level, 0, 0, except);
    if (network && send) {
        LevelMessage message;
        message.type = NetLevel;
        message.SetLevel(CDsShortNarrowConversion(levelGuid.c_str()).text);
        network->Broadcast(message);
    }
}

void CGame::SetSelectedLevel(CDsString guid, IDSEventHandler* except) {
    if (levelGuid.Compare(guid)) {
        levelGuid = guid;
        selectedLevel = 0;
        NotifySelectedLevel(except, true);
    }
}

CBulanciConfigStore::Level* CGame::FindLevelByGuid(CDsString guid) {
    for (int i = config.levels.size; i;) {
        CBulanciConfigStore::Level* entry = config.LevelAt(--i);
        if (!entry->guid.Compare(guid))
            return entry;
    }
    return 0;
}

CDSObject* CGame::GetResource(uint id) {
    if (id >= FirstLevelResource) {
        if (!selectedLevel)
            selectedLevel = FindLevelByGuid(levelGuid);
        return selectedLevel->storage->GetResource(id, 0);
    }
    return dsApp->resources->GetResource(id, 0);
}

CDSColor CGame::GetPlayerTint(int team) {
    return CDSColor(playerTints[team]);
}

static inline uchar Highlight(uchar channel, int step, int count) {
    return channel + step * (UCHAR_MAX - channel) / count;
}

static inline uchar Shadow(uchar channel, int step, int count) {
    return channel - step * channel / count;
}

void CGame::ApplyPlayerTint(uint* palette, CDSColor tint) {
    enum { TintIndex = 127, Highlights = 15, Shadows = 24 };
    memcpy(palette, basePlayerPalette, sizeof(basePlayerPalette));
    CDSColor* colors = reinterpret_cast<CDSColor*>(palette);
    colors[TintIndex].value = tint.value;
    for (int i = TintIndex - Highlights; i < TintIndex; ++i) {
        colors[i].red = Highlight(tint.red, TintIndex - i, Highlights);
        colors[i].green = Highlight(tint.green, TintIndex - i, Highlights);
        colors[i].blue = Highlight(tint.blue, TintIndex - i, Highlights);
    }
    for (int i = TintIndex + 1; i <= TintIndex + Shadows; ++i) {
        colors[i].red = Shadow(tint.red, i - TintIndex, Shadows);
        colors[i].green = Shadow(tint.green, i - TintIndex, Shadows);
        colors[i].blue = Shadow(tint.blue, i - TintIndex, Shadows);
    }
}

void CGame::BuildPlayerPalette(uint* palette, int team) {
    ApplyPlayerTint(palette, GetPlayerTint(team));
}

CGame::CGame() {
    app = dsApp;
    pendingException = 0;
    network = 0;
    modalChild = 0;
    keyboard = 0;
    selectedLevel = 0;
    ResetForLobby();
    const uint flags = EventSlot::PausedPeriodic;
    RegisterEventSlot(KeyboardTimer, PollIntervalMs, flags);
    RegisterEventSlot(BonusKeyTimer, BonusKeyDelayMs, flags);
    RegisterEventSlot(MinuteTimer, MinuteMs, flags);
    RegisterEventSlot(NetworkTimer, PollIntervalMs, flags);
    RegisterEventSlot(SessionListTimer, SecondMs, flags);
    RegisterEventSlot(CountdownTimer, SecondMs, flags);
    RegisterEventSlot(ImmediateTimer, 0, flags);
    RegisterEventSlot(RoundTimer, SecondMs, flags);
}

void* CGame::CreateObject() {
    return new CGame;
}

bool CGame::IsPeerPaused(uchar peer) const {
    return peers[peer].paused;
}

void CGame::SendWeaponSelection(uchar slot, uchar kind) {
    if (network) {
        WeaponMessage message = { NetEquipWeapon, slot, static_cast<CWeapon::Kind>(kind) };
        network->Broadcast(message);
    }
}

void CGame::SendSpecialPickup(uchar slot) {
    if (network) {
        PlayerMessage message = { NetShotgunPickup, slot };
        network->Broadcast(message);
    }
}

void CGame::SendPickup(uchar player, uchar kind, uchar itemSlot) {
    if (network) {
        PickupMessage message;
        message.type = NetPickup;
        message.player = player;
        message.itemSlot = itemSlot;
        message.kind = static_cast<CWeapon::Kind>(kind);
        network->Broadcast(message);
    }
}

void CGame::SendRespawn(uchar slot, uchar direction, const CDSImage::Point* position) {
    if (network) {
        RespawnMessage message;
        message.type = NetRespawn;
        message.direction = direction;
        message.slot = slot;
        message.position.Set(*position);
        network->Broadcast(message);
    }
}

void CGame::SetLocalPauseState(bool paused) {
    if (peers[localPeer].paused == paused)
        return;
    peers[localPeer].paused = paused;
    if (network) {
        PauseMessage message = { NetPauseState, localPeer, paused };
        network->Broadcast(message);
    }
    BroadcastEvent(GameEvent::PauseState, localPeer, paused, 0);
}

void CGame::SendSpecialPickupSpawn(const RECT* bounds) {
    if (network) {
        ShotgunSpawnMessage message;
        message.type = NetShotgunSpawn;
        message.position.Set(*bounds);
        network->Broadcast(message);
    }
}

void CGame::SendPickupSpawn(uchar kind, uchar itemSlot, const RECT* bounds) {
    if (network) {
        PickupSpawnMessage message;
        message.type = NetPickupSpawn;
        message.kind = static_cast<CWeapon::Kind>(kind);
        message.itemSlot = itemSlot;
        message.position.Set(*bounds);
        network->Broadcast(message);
    }
}

void CGame::SendPlayerState(uchar slot, uchar state, const RECT* bounds) {
    if (network) {
        PlayerStateMessage message;
        message.type = NetInput;
        message.slot = slot;
        message.state = state;
        message.position.Set(*bounds);
        network->Broadcast(message);
    }
}

void CGame::SendReload(uchar slot) {
    if (network) {
        PlayerMessage message = { NetReload, slot };
        network->Broadcast(message);
    }
}

void CGame::SendPlayerHit(uchar victim, uchar attacker, uchar flags, const CDSImage::Point* position) {
    if (network) {
        HitMessage message;
        message.type = NetHit;
        message.attacker = attacker;
        message.flags = flags;
        message.victim = victim;
        message.position.Set(*position);
        network->Broadcast(message);
    }
}

bool CGame::HasReachedDeathLimit(uchar slot) const {
    if (round.gameType == CBulanciConfigStore::DeathLimit && slot < GameSlot::PlayerCount)
        return players[slot].deathCount == DeathLimit();
    return false;
}

bool CGame::IsLocalPlayerSlot(uchar slot) const {
    return players[slot].peer->playerId == config.playerId;
}

void CGame::InitPeerFromConfig(int index) {
    peers[index].firstLocalPlayer = config.firstLocalPlayer;
    peers[index].localPlayerCount = config.localPlayerCount;
    peers[index].version = config.version;
    peers[index].playerId = config.playerId;
}

uchar CGame::GetPeerVersion(uchar index) {
    return peers[index].version;
}

void CGame::PrepareLobbySlots() {
    if (playerCount == 1)
        round.weaponMode = CBulanciConfigStore::AllWeapons;
    for (uchar i = peerCount; i != 0;) {
        if (GetPeerVersion(--i) < WeaponModeVersion) {
            config.supportsWeaponMode = false;
            return;
        }
    }
}

void CGame::OnPlayerDestroyed(DPID playerId) {
    if (sessionState == Joining)
        return;
    for (uchar peer = 0; peer < peerCount; ++peer) {
        if (peers[peer].playerId == playerId)
            CDSSimpleException::Throw(CDSException::PlayerLeft, GameText::PlayerLeft);
    }
}

void CGame::NotifyCountdown(bool send) {
    BroadcastEvent(GameEvent::Countdown, countdownStep, 0, 0);
    if (network && send) {
        CountdownStepMessage message = { NetCountdownStep, countdownStep };
        network->Broadcast(message);
    }
}

bool CGame::AllPeersInState(GamePeer::State state) const {
    bool mismatch = false;
    for (uchar peer = peerCount; peer--;) {
        if (peers[peer].state != state) {
            mismatch = true;
            break;
        }
    }
    return !mismatch;
}

uchar CGame::FindPeerForPlayer(uchar player) {
    uchar peer = peerCount;
    DPID playerId = players[player].peer->playerId;
    while (peer != 0) {
        --peer;
        if (peers[peer].playerId == playerId)
            return peer;
    }
    return 0;
}

int CGame::FindBonusTimerIndex(GameBonus::Kind bonus, uchar player) {
    uint key = GameEvent::BonusData(bonus, player);
    for (int i = bonusTimers.size; i != 0;) {
        --i;
        if (BonusTimerAt(i)->userData == key)
            return i;
    }
    return -1;
}

uchar* CGame::GetPlayerKeys(uchar player) {
    return config.ProfileAt(players[player].profile)->keys;
}

bool CGame::RemoveBonusTimer(GameBonus::Kind bonus, uchar player, bool remote) {
    if (!remote) {
        int index = FindBonusTimerIndex(bonus, player);
        if (index >= 0)
            bonusTimers.RemoveRange(index, 1);
        else
            return false;
    }
    return true;
}

CGame::ScheduledEvent* CGame::FindBonusTimer(GameBonus::Kind bonus, uchar player) {
    int index = FindBonusTimerIndex(bonus, player);
    return index >= 0 ? BonusTimerAt(index) : 0;
}

void CGame::EndBonus(GameBonus::Kind bonus, uchar player, bool remote) {
    if (IsTimedBonus(bonus) && !RemoveBonusTimer(bonus, player, remote))
        return;
    if (sessionState != Playing)
        return;
    if (!remote && network) {
        BonusMessage message = { NetEndBonus, bonus, player };
        network->Broadcast(message);
    }
    if (IsArenaOpen())
        CurrentArena()->HideBonus(bonus, player, remote);
}

void CGame::SendChat(uchar player, const CDsString& text, IDSEventHandler* exclude) {
    BroadcastEvent(GameEvent::Chat, player, GameEvent::ChatData(text), exclude);
    if (network) {
        PlayerTextMessage message;
        DWORD bytes = message.SetText(NetChat, player, text);
        network->Send(DPID_ALLPLAYERS, &message, bytes, DPSEND_GUARANTEED);
    }
}

void CGame::ScheduleBonusExpiration(GameBonus::Kind bonus, uchar player, uint delayMs, bool remote) {
    if (!remote) {
        ScheduledEvent* event = RegisterEventSlot(EventSlot::Append, delayMs, EventSlot::TrackTime);
        uint index = event->index;
        GetEventSlot(index)->userData = GameEvent::BonusData(bonus, player);
        bonusTimers.Insert(event, NULL, true);
    }
}

void CGame::StartBonus(GameBonus::Kind bonus, uchar player, bool remote) {
    if (sessionState != Playing)
        return;
    if (!IsTimedBonus(bonus)) {
        if (bonus == GameBonus::Time) {
            if (player < CBulanciConfigStore::MaxLocalPlayers)
                remainingSeconds += TimeBonusSeconds;
            else {
                int remaining = remainingSeconds - TimeBonusSeconds;
                remainingSeconds = static_cast<ushort>(remaining > 1 ? remaining : 1);
            }
        }
    } else {
        ScheduledEvent* event = FindBonusTimer(bonus, player);
        if (event) {
            SetEventLastFireMs(event->index, EventSlot::Now);
            return;
        }
        ScheduleBonusExpiration(bonus, player, BonusDurationMs, remote);
    }
    if (!remote && network) {
        BonusMessage message = { NetStartBonus, bonus, player };
        network->Broadcast(message);
    }
    if (IsArenaOpen())
        CurrentArena()->ShowBonus(bonus, player, remote);
}

ClassRegEntry* CGame::GetObjectClassTable() {
    return &classInfo;
}

CGame::~CGame() {
    TeardownNetworkSession();
}

void CGame::RebuildLevelList(const CDsString* guids, int count) {
    levelGuids.Clear();
    for (int i = 0; i < count; ++i)
        levelGuids.Add(guids[i], 0, true);
    selectedLevel = 0;
}

void CGame::BeginMessageBuffering() {
    if (network)
        bufferedMessages.SetSize(0);
    bufferingMessages = true;
}

void CGame::StartCountdown() {
    remainingSeconds = static_cast<ushort>(config.round.scoreLimits[CBulanciConfigStore::TimeLimit]);
    ResumeSlot(RoundTimer, EventSlot::Now);
    CurrentArena()->ShowCountdown(remainingSeconds);
}

void CGame::CollectPauseTimers(CDynPtrArray* entries) {
    if (!GetEventSlot(RoundTimer)->IsSuspended())
        PauseEntry::Append(entries, GetEventSlot(RoundTimer));
    if (!GetEventSlot(KeyboardTimer)->IsSuspended())
        PauseEntry::Append(entries, GetEventSlot(KeyboardTimer));
    for (int i = bonusTimers.size; i;)
        PauseEntry::Append(entries, BonusTimerAt(--i));
}

void CGame::DrainRecordedNetMessages() {
    bufferingMessages = false;
    if (network) {
        while (HasBufferedMessages()) {
            DPID sender;
            DWORD length;
            bufferedMessages.ReadValue(sender);
            bufferedMessages.ReadValue(length);
            bufferedMessages.ReadBytes(receiveBuffer.get(), length);
            ProcessNetworkMessage(sender, receiveBuffer.get(), length);
        }
        bufferedMessages.SetSize(0);
    }
}

void CGame::ProcessNetworkMessage(DPID sender, const void* message, DWORD) {
    const NetworkMessage& incoming = *static_cast<const NetworkMessage*>(message);
    if (sender == DPID_SYSMSG) {
        switch (incoming.system.dwType) {
        case DPSYS_DESTROYPLAYERORGROUP:
            OnPlayerDestroyed(incoming.destroyed.dpId);
            break;
        case DPSYS_SESSIONLOST:
            CDSDirectXException::ThrowFromHResult(CDSDirectXException::DirectPlay, DPERR_SESSIONLOST);
            break;
        case DPSYS_HOST:
            CDSSimpleException::Throw(CDSException::PlayerLeft, GameText::PlayerLeft);
            break;
        }
        return;
    }

    switch (incoming.type) {
    case NetJoin: {
        if (!IsHost())
            break;
        const JoinHeader& request = incoming.join.header;
        const uchar& requested = request.localPlayerCount;
        uchar packet[sizeof(RosterMessage)];
        RosterMessage* roster = new (packet) RosterMessage;
        RosterHeader& reply = roster->header;
        memset(&reply, 0, sizeof(reply));
        reply.type = NetRoster;
        reply.recipient = sender;
        if (joinedPlayers + requested <= playerCount) {
            CDsString sharedGuids[SharedLevelCapacity];
            int count = 0;
            int remaining = request.levelCount;
            const char* source = incoming.join.levelGuids;
            while (remaining--) {
                LevelGuidText guidText(source);
                CDsString guid(CDsShortWideConversion(guidText.text));
                const int available = levelGuids.count;
                for (int i = 0; i < available; ++i) {
                    const CDsString& candidate = levelGuids.entries[i];
                    if (!candidate.Compare(guid)) {
                        sharedGuids[count++] = guid;
                        break;
                    }
                }
                source += LevelGuidLength;
            }
            if (count) {
                RebuildLevelList(sharedGuids, count);
                GamePeer* peer = &peers[peerCount++];
                peer->firstLocalPlayer = joinedPlayers;
                peer->localPlayerCount = requested;
                peer->version = request.version;
                peer->playerId = sender;
                for (uchar i = 0; i < requested; ++i)
                    players[joinedPlayers++].peer = peer;
                for (uchar i = 0; i < joinedPlayers; ++i) {
                    reply.versions[i] = players[i].peer->version;
                    reply.playerIds[i] = players[i].peer->playerId;
                }
                char* destination = roster->levelGuids;
                for (int i = count; i--;) {
                    memcpy(
                        destination, CDsShortNarrowConversion(sharedGuids[i].c_str()).text, LevelGuidLength);
                    destination += LevelGuidLength;
                }
                reply.levelCount = count;
            } else {
                reply.rejection.reason = NoSharedLevel;
            }
        } else if (sessionState == WaitingForPlayers) {
            reply.rejection.reason = TooManyLocalPlayers;
        }
        reply.joinedPlayers = joinedPlayers;
        reply.playerCount = playerCount;
        reply.seed = seed;
        BroadcastPacket(*roster);
        if (joinedPlayers == playerCount && sessionState == WaitingForPlayers)
            IDSEventHandler::PostEventIfPresent(
                modalChild, CDSEventRecord::Command, CDSEventRecord::Accept, 0, 0);
        break;
    }
    case NetRoster: {
        const RosterHeader& reply = incoming.roster.header;
        if (sessionState == Joining) {
            if (reply.recipient != config.playerId)
                break;
            if (reply.Rejected()) {
                switch (reply.rejection.reason) {
                case SessionStarted:
                    CDSSimpleException::Throw(CDSException::JoinRejected, GameText::GameAlreadyRunning);
                    break;
                case TooManyLocalPlayers:
                    CDSSimpleException::Throw(CDSException::JoinRejected, GameText::TooManyLocalPlayers);
                    break;
                case NoSharedLevel:
                    CDSSimpleException::Throw(CDSException::JoinRejected, GameText::NoCommonLevels);
                    break;
                }
            }
            sessionState = WaitingForPlayers;
        } else if (reply.Rejected()) {
            break;
        }
        seed = reply.seed;
        playerCount = reply.playerCount;
        joinedPlayers = reply.joinedPlayers;
        peerCount = 0;
        DPID lastPlayerId = 0;
        GamePeer* peer;
        for (uchar i = 0; i < joinedPlayers; ++i) {
            if (lastPlayerId != reply.playerIds[i]) {
                peer = &peers[peerCount++];
                peer->firstLocalPlayer = i;
                peer->localPlayerCount = 0;
                lastPlayerId = peer->playerId = reply.playerIds[i];
                peer->version = reply.versions[i];
                if (lastPlayerId == config.playerId)
                    config.firstLocalPlayer = i;
            }
            players[i].peer = peer;
            ++peer->localPlayerCount;
        }
        CDsString sharedGuids[SharedLevelCapacity];
        const char* source = incoming.roster.levelGuids;
        for (int i = 0; i < reply.levelCount; ++i) {
            LevelGuidText guidText(source);
            sharedGuids[i].Assign(CDsShortWideConversion(guidText.text));
            source += LevelGuidLength;
        }
        RebuildLevelList(sharedGuids, reply.levelCount);
        if (joinedPlayers == playerCount) {
            IDSEventHandler::PostEventIfPresent(
                modalChild, CDSEventRecord::Command, CDSEventRecord::Accept, 0, 0);
            if (!GetEventSlot(NetworkTimer)->IsSuspended())
                SuspendSlot(NetworkTimer);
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
        const PlayerTextMessage& rename = incoming.playerText;
        players[rename.player].name.Assign(rename.text);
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
        round.weaponMode = incoming.weaponMode.mode;
        NotifyWeaponMode(0, false);
        break;
    case NetLevel: {
        const LevelMessage& selected = incoming.level;
        levelGuid.Assign(CDsShortWideConversion(selected.guid));
        selectedLevel = 0;
        NotifySelectedLevel(0, false);
        break;
    }
    case NetChat: {
        const PlayerTextMessage& chat = incoming.playerText;
        CDsString text(chat.text);
        BroadcastEvent(GameEvent::Chat, chat.player, GameEvent::ChatData(text), 0);
        break;
    }
    case NetCountdownStep:
        countdownStep = incoming.countdown.step;
        NotifyCountdown(false);
        break;
    case NetReady: {
        peers[incoming.ready.peer].state = incoming.ready.state;
        CDSView* child = modalChild;
        if (child && AllPeersInState(incoming.ready.state))
            child->PostEvent(CDSEventRecord::Command, CDSEventRecord::Accept, 0, 0);
        break;
    }
    case NetProgress: {
        const ProgressMessage& progress = incoming.progress;
        BroadcastEvent(GameEvent::Progress, progress.state, progress.value, 0);
        break;
    }
    case NetEquipWeapon:
        if (sessionState == Playing)
            CurrentArena()->EquipPlayerWeapon(incoming.weapon.slot, incoming.weapon.kind);
        break;
    case NetInput:
        if (sessionState == Playing) {
            const PlayerStateMessage& input = incoming.playerState;
            CDSImage::Point position = input.position.ToPoint();
            CurrentArena()->ReceivePlayerState(input.slot, input.state, position);
        }
        break;
    case NetFire:
        if (sessionState == Playing)
            CurrentArena()->OnRemotePrimaryAction(incoming.player.slot);
        break;
    case NetHit:
        if (sessionState == Playing) {
            const HitMessage& hit = incoming.hit;
            CDSImage::Point position = hit.position.ToPoint();
            CurrentArena()->ResolvePlayerHit(hit.victim, hit.attacker, hit.flags, &position, false);
        }
        break;
    case NetRespawn:
        if (sessionState == Playing) {
            const RespawnMessage& spawn = incoming.respawn;
            CDSImage::Point position = spawn.position.ToPoint();
            CurrentArena()->OnRemoteRespawn(spawn.slot, spawn.direction, &position);
        }
        break;
    case NetReload:
        if (sessionState == Playing)
            CurrentArena()->OnRemoteReload(incoming.player.slot);
        break;
    case NetEndRound:
        if (sessionState == Playing)
            CDSView::GetModalView()->PostEvent(
                CDSEventRecord::Command,
                incoming.endRound.completed ? GameEvent::RoundComplete : GameEvent::AbortRound, 0, 0);
        break;
    case NetRoundTime:
        if (sessionState == Playing) {
            remainingSeconds = incoming.roundTime.seconds;
            CurrentArena()->ShowCountdown(remainingSeconds);
        }
        break;
    case NetShotgunSpawn:
        if (sessionState == Playing) {
            const ShotgunSpawnMessage& spawn = incoming.shotgun;
            CDSImage::Point position = spawn.position.ToPoint();
            CurrentArena()->PlaceSpecialPickup(position);
        }
        break;
    case NetShotgunPickup:
        if (sessionState == Playing)
            CurrentArena()->OnRemoteSpecialPickup(incoming.player.slot);
        break;
    case NetPickupSpawn:
        if (sessionState == Playing) {
            const PickupSpawnMessage& spawn = incoming.spawn;
            CDSImage::Point position = spawn.position.ToPoint();
            CurrentArena()->PlaceWorldPickup(spawn.kind, spawn.itemSlot, position);
        }
        break;
    case NetPickup:
        if (sessionState == Playing)
            CurrentArena()->OnRemotePickup(
                incoming.pickup.player, incoming.pickup.kind, incoming.pickup.itemSlot);
        break;
    case NetScript:
        if (sessionState == Playing && commStream) {
            const ScriptMessage& script = incoming.script;
            commStream->SetSize(0);
            commStream->WriteBytes(script.payload, script.size);
            commStream->Seek(0, IDSStream::SeekFromStart);
            CurrentArena()->ReceiveCustomScriptPayload(commStream);
        }
        break;
    case NetPauseState:
        if (sessionState == Playing) {
            peers[incoming.pause.peer].paused = incoming.pause.paused;
            BroadcastEvent(GameEvent::PauseState, incoming.pause.peer, incoming.pause.paused, 0);
        }
        break;
    case NetStartBonus:
        StartBonus(incoming.bonus.kind, incoming.bonus.player, true);
        break;
    case NetEndBonus:
        EndBonus(incoming.bonus.kind, incoming.bonus.player, true);
        break;
    }
}

void CGame::OnTimer(uint index) {
    try {
        if (index == KeyboardTimer) {
            SetEventLastFireMs(index, EventSlot::Now);
            if (!roundActive)
                return;
            CGaming* arena = CurrentArena();
            if (!arena)
                return;
            keyboard->Poll();
            uchar player = config.firstLocalPlayer;
            for (uchar remaining = config.localPlayerCount; remaining--; ++player) {
                uchar* keys = GetPlayerKeys(player);
                for (uchar action = 0; action < CBulanciConfigStore::ActionCount; ++action) {
                    switch (keyboard->GetKeyEdge(keys[action])) {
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
            SetEventLastFireMs(NetworkTimer, EventSlot::Now);
            DPID sender = 0;
            bool retry = true;
            while (retry) {
                DWORD length = receiveCapacity;
                HRESULT result = network->Receive(&sender, receiveBuffer.get(), &length);
                switch (result) {
                case DPERR_BUFFERTOOSMALL:
                    receiveBuffer.resize(length);
                    receiveCapacity = length;
                    break;
                case DP_OK:
                    if (bufferingMessages && sender != DPID_SYSMSG) {
                        NetCommand command = static_cast<NetCommand>(receiveBuffer.front());
                        if (command >= NetEquipWeapon && command <= NetPickup) {
                            bufferedMessages.WriteValue(sender);
                            bufferedMessages.WriteValue(length);
                            bufferedMessages.WriteBytes(receiveBuffer.get(), length);
                            retry = false;
                            break;
                        }
                    }
                    ProcessNetworkMessage(sender, receiveBuffer.get(), length);
                    retry = false;
                    break;
                case DPERR_NOMESSAGES:
                    retry = false;
                    break;
                default:
                    CDSDirectXException::ThrowFromHResult(CDSDirectXException::DirectPlay, result);
                }
            }
            break;
        }
        case SessionListTimer: {
            SetEventLastFireMs(SessionListTimer, EventSlot::Now);
            CSessionList* sessions = static_cast<CSessionList*>(modalChild);
            CSessionItem* selected = sessions->SelectedSession();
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
                CDSDirectXException::ThrowFromHResult(CDSDirectXException::DirectPlay, result);
            }
            if (!selected) {
                if (sessions->GetListBox()->Count())
                    sessions->GetListBox()->SetItemSelected(0, true);
            } else {
                sessions->SelectSession(instance);
            }
            break;
        }
        case CountdownTimer:
            SetEventLastFireMs(CountdownTimer, EventSlot::Now);
            if (++countdownStep < CGameCounter::StepCount)
                NotifyCountdown(true);
            else
                --countdownStep;
            break;
        case RoundTimer:
            static_cast<CGaming*>(modalChild)->ShowCountdown(remainingSeconds - 1);
            break;
        case BonusKeyTimer:
            bonusKeys[bonusKeyCount] = 0;
            for (uchar bonus = 0; bonus < _countof(bonusKeySequences); ++bonus) {
                if (!strcmp(bonusKeys + 1, bonusKeySequences[bonus])) {
                    StartBonus(static_cast<GameBonus::Kind>(bonus), bonusKeys[0] - '1', false);
                    break;
                }
            }
            bonusKeyCount = 0;
            SuspendSlot(BonusKeyTimer);
            break;
        default: {
            uint data = GetEventSlot(index)->userData;
            GameBonus::Kind bonus = GameEvent::BonusKind(data);
            EndBonus(bonus, GameEvent::BonusPlayer(data), false);
            break;
        }
        }
    } catch (CDSException* error) {
        if (pendingException)
            error->ReleaseObject();
        else
            pendingException = error;
        IDSEventHandler::PostEventIfPresent(
            modalChild, CDSEventRecord::Command, GameEvent::PendingException, 0, 0);
    }
}

void CGame::ShowConnectingDialog() {
    CMsgDialog dialog(gameTexts[GameText::WaitingForPlayers], CMsgDialog::CancelButton);
    DoModalChild(&dialog, true);
}

ushort CGame::DoModalChild(CDSView* child, bool processNetwork) {
    if (processNetwork && network)
        ResumeSlot(NetworkTimer, EventSlot::Now);
    modalChild = child;
    ushort result = child->DoModal(app);
    modalChild = 0;
    if (processNetwork)
        SuspendActiveTimer(NetworkTimer);
    switch (result) {
    case CDSEventRecord::Quit:
        CDSSimpleException::Throw(CDSException::Quit, GameText::Empty);
        break;
    case CDSEventRecord::Cancel:
        CDSSimpleException::Throw(CDSException::Cancelled, GameText::OperationCancelled);
    case GameEvent::PendingException:
        ThrowPendingException();
    }
    return result;
}

void CGame::StartGame() {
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
        config.levelGuid = levelGuid;
        for (int i = peerCount; i--;)
            peers[i].roundProgress = 0;
        for (int i = playerCount; i--;) {
            players[i].kills = 0;
            players[i].deathCount = 0;
            players[i].eliminationOrder = Player::NotEliminated;
        }
        nextEliminationOrder = 0;
        if (IsHost() && network) {
            ProgressMessage message;
            message.type = NetProgress;
            message.state = GamePeer::LoadingLevel;
            message.value = 0;
            network->Broadcast(message);
        }

        CGaming arena(this);
        bool attached = false;
        bool observing = false;
        bool counting = false;
        CGameCounter counter(arena.GetPreface());
        try {
            keyboard = new CDirectKeyb;
            app->AddChild(&counter);
            attached = true;
            app->FrameBody();
            arena.LoadLevelMusic();
            sessionState = WaitingForLevel;
            if (network) {
                peers[localPeer].state = GamePeer::LevelReady;
                ReadyMessage ready = { NetReady, localPeer, GamePeer::LevelReady };
                network->Broadcast(ready);
                if (!AllPeersInState(GamePeer::LevelReady))
                    ShowConnectingDialog();
            }
            AddObserver(&counter);
            observing = true;
            sessionState = CountingDown;
            countdownStep = CGameCounter::BeforeFirstStep;
            if (IsHost()) {
                ResumeSlot(CountdownTimer, EventSlot::Now);
                counting = true;
            }
            DoModalChild(&counter, true);
            if (counting) {
                counting = false;
                SuspendSlot(CountdownTimer);
            }
            observing = false;
            RemoveObserver(&counter);
            attached = false;
            app->DetachChild(&counter);
        } catch (CDSException*) {
            if (counting)
                SuspendSlot(CountdownTimer);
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
            ResumeSlot(KeyboardTimer, EventSlot::Now);
            AddObserver(&arena);
            watchingArena = true;
            DoModalChild(&arena, true);
            watchingArena = false;
            RemoveObserver(&arena);
            SuspendActiveTimer(KeyboardTimer);
            keyboard->ReleaseObject();
            keyboard = 0;
        } catch (CDSException*) {
            if (!IsSlotSuspended(BonusKeyTimer))
                SuspendSlot(BonusKeyTimer);
            if (watchingArena)
                RemoveObserver(&arena);
            if (keyboard) {
                if (!IsSlotSuspended(KeyboardTimer))
                    SuspendSlot(KeyboardTimer);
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

void CGame::PickSession(GUID& session) {
    CSessionList dialog;
    ResumeSlot(SessionListTimer, EventSlot::Now);
    try {
        DoModalChild(&dialog, false);
        SuspendSlot(SessionListTimer);
    } catch (CDSException*) {
        SuspendSlot(SessionListTimer);
        throw;
    }
    CSessionItem* selected = dialog.SelectedSession();
    session = selected->sessionGuid;
}

CScoreItem* CGame::RecordLevelScore() {
    CBulanciConfigStore::Level* entry = FindLevelByGuid(levelGuid);
    CLevelScore* scores = FindLevelScore();
    if (!scores) {
        scores = new CLevelScore;
        scores->levelGuid = entry->guid;
        config.levelScores.Append(scores);
    }
    int deaths = players[0].deathCount;
    int kills = players[0].kills;
    return scores->AddPlayerScore(GetPlayerName(0), kills, deaths);
}

CLevelScore* CGame::FindLevelScore() {
    CBulanciConfigStore::Level* entry = FindLevelByGuid(levelGuid);
    CLevelScore* score = static_cast<CLevelScore*>(config.levelScores.GetFirst());
    while (score && entry->guid.Compare(score->levelGuid))
        score = static_cast<CLevelScore*>(config.levelScores.GetNext(score));
    return score;
}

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

void CGame::CopyScoreBlockToSlot(uchar slot, uint kills, const uint* killsByVictim) {
    if (slot < GameSlot::PlayerCount) {
        players[slot].kills = kills;
        for (int victim = 0; victim < GameSlot::PlayerCount; ++victim)
            players[slot].killsByVictim[victim] = killsByVictim[victim];
    }
}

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

void CGame::ClearSchedulerChildren() {
    for (int i = bonusTimers.size; i;) {
        ScheduledEvent* event = BonusTimerAt(--i);
        FreeSlotIfLive(event->index);
    }
    bonusTimers.Clear();
}

void CGame::TeardownNetworkSession() {
    if (network) {
        network->ReleaseObject();
        network = 0;
    }
    bufferedMessages.Close();
}

void CGame::EndRound(bool notify, ushort command) {
    for (uint i = 0; i < TimerCount; ++i)
        SuspendActiveTimer(i);
    roundActive = false;
    app->ClearKeyBlocks();
    if (network && notify) {
        EndRoundMessage message = { NetEndRound, command == GameEvent::RoundComplete };
        network->Broadcast(message);
    }
}

void CGame::SendCountdown(ushort seconds) {
    remainingSeconds = seconds;
    if (network) {
        RoundTimeMessage message = { NetRoundTime, seconds };
        network->Broadcast(message);
    }
}
