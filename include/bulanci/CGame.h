#ifndef _C_GAME
#define _C_GAME

#include <globals.h>
#include <Guiddef.h>
#include "CDynPtrArray.h"
#include "CDSImage.h"
#include "CDSUpdatedItem.h"
#include "CDsString.h"
#include "IDSStream.h"
#include "CDSEasyMemStream.h"
#include "IDSSubject.h"
#include "CBulanciConfigStore.h"
#include "CLevelNameList.h"
#include "CDSHeapBuffer.h"

class CDSApp;

class IDSStream;

class CGame : public CDSObject, public IDSUpdated, public IDSSubject {
    friend class CBulanek;
    friend class CBulanci;
    friend class CStartGame2;
    friend class CScore;
    friend class CGaming;
    friend class CChatEdit;
    friend class CGameTypeDlg;
    friend class CPauseDlg;
    enum SessionState {
        Inactive, Joining, WaitingForPlayers, Configuring, WaitingForLevel, CountingDown, Playing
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
        NetMidGameStatus = 10,
        NetPause = 11,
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
        NetTeamScore = 22,
        NetOpposingScore = 23,
        NetPickupSpawn = 24,
        NetPickup = 25,
        NetGameOption = 100
    };

    // The configuration and network records use 35-byte players and 13-byte slots.
#pragma pack(push, 1)
    struct SlotProfile {
        uint key;
        uchar profile;
        uchar firstPlayer;
        uchar playerCount;
    };
    struct Player {
        uchar color;
        uchar profile;
        CDsString name;
        SlotProfile* slot;
        uint score;
        uint scoreBySlot[4];
        int deathCount;
        uchar eliminationOrder;
    };
    struct Slot {
        SlotProfile settings;
        uchar state;
        uint roundProgress;
        uchar midGameStatus;
    };
    struct RoundSettings {
        uchar gameType;
        uchar field19D;
        uint scoreLimits[3];
    };
    struct JoinMessage {
        uchar type, signature, playerCount;
        int levelCount;
        char reserved[35];
        char levels[0x4000 - 42];
    };
    struct RosterHeader {
        uchar type;
        uint recipient;
        uchar limit, count;
        uchar profiles[4];
        uint keys[4];
        uint seed;
        int levelCount;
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
        uchar type, option;
    };
    struct RenameMessage {
        uchar type, player;
        wchar_t name[2047];
    };
    struct CountdownMessage {
        uchar type;
        ushort seconds;
    };
    struct ChatMessage {
        uchar type, color;
        wchar_t text[2047];
    };
    struct LevelMessage {
        uchar type;
        char level[37];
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
        uchar payload[4096 - 3];
    };
#pragma pack(pop)
    typedef IDSUpdated::EventSlot ScheduledEvent;
    union ColorSeed {
        uint value;
        struct Channels { uchar blue, green, red, alpha; } channels;
        explicit ColorSeed(uint color) : value(color) {}
        ColorSeed(const ColorSeed& color) : value(color.value) {}
    };
    STATIC_ASSERT(sizeof(Player) == 0x23);
    STATIC_ASSERT(sizeof(Slot) == 0x0d);
    STATIC_ASSERT(sizeof(GameTypeMessage) == 6);
    STATIC_ASSERT(sizeof(LevelMessage) == 38);
    STATIC_ASSERT(sizeof(RenameMessage) == 4096);
    STATIC_ASSERT(sizeof(JoinMessage) == 0x4000);
    STATIC_ASSERT(sizeof(RosterHeader) == 35);
    STATIC_ASSERT(sizeof(HitMessage) == 8);
    STATIC_ASSERT(sizeof(CountdownMessage) == 3);
    STATIC_ASSERT(sizeof(ChatMessage) == 4096);
    STATIC_ASSERT(sizeof(PlayerStateMessage) == 7);
    STATIC_ASSERT(sizeof(ColorSeed) == 4);
    STATIC_ASSERT(sizeof(ScriptMessage) == 4096);

    uchar sessionState;
    CBulanciConfigStore config;
    uchar unknownBA[2];
    CLevelNameList levelNames;
    CDsString level;
    CBulanciConfigStore::Level* selectedLevel;
    uint seed;
    uchar playerCount;
    uchar joinedPlayers;
    uchar slotCount;
    uchar localSlot;
    Player players[4];
    Slot slots[4];
    RoundSettings round;
    CDSStreamRef commStream;
    CDSEasyMemStream bufferedMessages;
    bool HasBufferedMessages() { return bufferedMessages.TellPosition() != bufferedMessages.GetSize(); }
    CDSDirectPlay* network;
    CDSHeapBuffer receiveBuffer;
    uint receiveCapacity;
    uchar countdownStep;
    uchar nextEliminationOrder;
    CDSApp* app;
    CDSException* pendingException;
    CDSView* modalChild;
    CDynPtrArray events;
    CDirectKeyb* keyboard;
    bool roundActive;
    bool bufferingMessages;
    ushort countdown;
    char keySequence[20];
    uint keyCount;
public:
    // !DECL 0x00412520 BEGIN
    /* 412520 */ void BeginMessageBuffering();
    // !DECL 0x00412520 END
    // !DECL 0x004129c0 BEGIN
    /* 4129C0 */ void StartCountdown();
    // !DECL 0x004129c0 END
    // !DECL 0x00412fa0 BEGIN
    /* 412FA0 */ void CollectPauseTimers(CDynPtrArray* entries);
    // !DECL 0x00412fa0 END
    // !DECL 0x00415f80 BEGIN
    /* 415F80 */ void DrainRecordedNetMessages();
    // !DECL 0x00415f80 END
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    // !DECL 0x00416030 BEGIN
    /* 416030 */ virtual void OnTimer(uint index);
    // !DECL 0x00416030 END
    // !DECL 0x00413510 BEGIN
    /* 413510 */ void ResetForLobby();
    // !DECL 0x00413510 END
    // !DECL 0x004130e0 BEGIN
    /* 4130E0 */ void ClearSchedulerChildren();
    // !DECL 0x004130e0 END
    // !DECL 0x00412460 BEGIN
    /* 412460 */ void TeardownNetworkSession();
    // !DECL 0x00412460 END
	// !DECL 0x00414a80 BEGIN
	/* 414A80 */ CGame();
	// !DECL 0x00414a80 END
	// !DECL 0x00415ef0 BEGIN
	/* 415EF0 */ static void* __cdecl CreateObject();
	// !DECL 0x00415ef0 END
	// !DECL 0x00412df0 BEGIN
	/* 412DF0 */ void SendCustomScriptPayload(IDSStream* stream);
	// !DECL 0x00412df0 END
	// !DECL 0x00412c70 BEGIN
	/* 412C70 */ void NotifyPlayerColor(uchar player, IDSEventHandler* except, bool send);
	// !DECL 0x00412c70 END
	// !DECL 0x00412cd0 BEGIN
	/* 412CD0 */ void NotifyGameType(IDSEventHandler* except, bool send);
	// !DECL 0x00412cd0 END
	// !DECL 0x00412d40 BEGIN
	/* 412D40 */ void NotifyGameOption(IDSEventHandler* except, bool send);
	// !DECL 0x00412d40 END
	// !DECL 0x00412e90 BEGIN
	/* 412E90 */ void SetPlayerColor(uchar player, uchar color, IDSEventHandler* except);
	// !DECL 0x00412e90 END
	// !DECL 0x00412ed0 BEGIN
	/* 412ED0 */ void SetGameType(uchar gameType, uint value, IDSEventHandler* except);
	// !DECL 0x00412ed0 END
	// !DECL 0x00412f10 BEGIN
	/* 412F10 */ void SetGameOption(uchar option, IDSEventHandler* except);
	// !DECL 0x00412f10 END
	// !DECL 0x004139b0 BEGIN
	/* 4139B0 */ void NotifyPlayerName(uchar player, IDSEventHandler* except, bool send);
	// !DECL 0x004139b0 END
	// !DECL 0x00413a80 BEGIN
	/* 413A80 */ void SetPlayerName(uchar player, CDsString name, IDSEventHandler* except);
	// !DECL 0x00413a80 END
	// !DECL 0x00414340 BEGIN
	/* 414340 */ void NotifySelectedLevel(IDSEventHandler* except, bool send);
	// !DECL 0x00414340 END
	// !DECL 0x00414420 BEGIN
	/* 414420 */ void SetSelectedLevel(CDsString name, IDSEventHandler* except);
	// !DECL 0x00414420 END
    // !DECL 0x00413560 BEGIN
    /* 413560 */ CBulanciConfigStore::Level* FindResourceByName(CDsString name);
    // !DECL 0x00413560 END
	// !DECL 0x00413b20 BEGIN
	/* 413B20 */ CDSObject* GetResource(uint id);
	// !DECL 0x00413b20 END
	// !DECL 0x00413200 BEGIN
	/* 413200 */ static ColorSeed CopyDefaultPaletteSeed(int team);
	// !DECL 0x00413200 END
	// !DECL 0x00413220 BEGIN
	/* 413220 */ static void BuildPaletteLut(uint* palette, ColorSeed tint);
	// !DECL 0x00413220 END
	// !DECL 0x00413c50 BEGIN
	/* 413C50 */ static void BuildTeamPaletteLut(uint* palette, int team);
	// !DECL 0x00413c50 END
	// !DECL 0x00412490 BEGIN
	/* 412490 */ uchar GetMaxAmmoForKind(uchar kind) const;
	// !DECL 0x00412490 END
	// !DECL 0x00412930 BEGIN
	/* 412930 */ uchar GetPlayerColor(uchar slot) const;
	// !DECL 0x00412930 END
	// !DECL 0x00412910 BEGIN
	/* 412910 */ const CDsString& GetPlayerName(uchar slot) const;
	// !DECL 0x00412910 END
	// !DECL 0x00412b60 BEGIN
	/* 412B60 */ void SendPlayerFire(uchar slot);
	// !DECL 0x00412b60 END
    bool HasNetwork() const { return network != 0; }
    uint RandomSeed() const { return seed; }
    // !DECL 0x00412640 BEGIN
    /* 412640 */ uchar FirstBindingIndex() const;
    // !DECL 0x00412640 END
    uchar FirstLocalPlayer() const { return config.firstLocalPlayer; }
    uchar LocalPlayerCount() const { return config.localPlayerCount; }
    uchar PlayerCount() const { return playerCount; }
    bool IsCommitted() const { return config.committed != 0; }
    CBulanciConfigStore& Settings() { return config; }
    CBulanciConfigStore::Level* GetLevel(int index) {
        return FindResourceByName(levelNames.entries[index]);
    }
    uchar* LobbySettings() { return config.options; }
    // !DECL 0x00412660 BEGIN
    /* 412660 */ uchar GetModeAndScoreLimit(uint& limit) const;
    // !DECL 0x00412660 END
    // !DECL 0x004128a0 BEGIN
    /* 4128A0 */ void SetPlayerDeathCount(uchar slot, int deaths);
    // !DECL 0x004128a0 END
    // !DECL 0x004127d0 BEGIN
    /* 4127D0 */ void ThrowPendingException();
    // !DECL 0x004127d0 END
    // !DECL 0x00413620 BEGIN
    /* 413620 */ void LoadLocalPlayerBindings();
    // !DECL 0x00413620 END
    // !DECL 0x00413390 BEGIN
    /* 413390 */ bool AppendKeyToInputBuffer(uchar key, bool pressed);
    // !DECL 0x00413390 END
    // !DECL 0x00414640 BEGIN
    /* 414640 */ void SyncLobbySettings();
    // !DECL 0x00414640 END
    // !DECL 0x00414dd0 BEGIN
    /* 414DD0 */ void OpenNetworkSession();
    // !DECL 0x00414dd0 END
	// !DECL 0x00412680 BEGIN
	/* 412680 */ int GetPlayerScoreForMode(uchar slot) const;
	// !DECL 0x00412680 END
	// !DECL 0x004126e0 BEGIN
	/* 4126E0 */ int GetPlayerScoreForRanking(uchar slot) const;
	// !DECL 0x004126e0 END
	// !DECL 0x00414250 BEGIN
	/* 414250 */ void SetCommStream(IDSStream* stream);
	// !DECL 0x00414250 END
    uchar ColorCount() const { return config.localPlayerCount; }
    uchar ChatColor() const { return config.firstLocalPlayer; }
	// !DECL 0x00412590 BEGIN
	/* 412590 */ uchar GetPlayerMidGameStatus(uchar slot) const;
	// !DECL 0x00412590 END
	// !DECL 0x00412a40 BEGIN
	/* 412A40 */ void SendPickup(uchar slot, uchar kind);
	// !DECL 0x00412a40 END
    // !DECL 0x00412990 BEGIN
    /* 412990 */ void SendSpecialPickup(uchar slot);
    // !DECL 0x00412990 END
    // !DECL 0x00412a80 BEGIN
    /* 412A80 */ void SendPickup(uchar slot, uchar kind, uchar itemSlot);
    // !DECL 0x00412a80 END
    // !DECL 0x00412bf0 BEGIN
    /* 412BF0 */ void SendRespawn(uchar slot, uchar direction, const CDSImage::Point* position);
    // !DECL 0x00412bf0 END
    // !DECL 0x00412950 BEGIN
    /* 412950 */ void SendSpecialPickupSpawn(const RECT* bounds);
    // !DECL 0x00412950 END
    // !DECL 0x00412ac0 BEGIN
    /* 412AC0 */ void SendPickupSpawn(uchar kind, uchar slot, const RECT* bounds);
    // !DECL 0x00412ac0 END
    // !DECL 0x004124a0 BEGIN
    /* 4124A0 */ void SetLocalMidGameStatus(uchar status);
    // !DECL 0x004124a0 END
	// !DECL 0x00412b10 BEGIN
	/* 412B10 */ void SendPlayerState(uchar slot, uchar state, const RECT* bounds);
	// !DECL 0x00412b10 END
	// !DECL 0x00412c40 BEGIN
	/* 412C40 */ void SendReload(uchar slot);
	// !DECL 0x00412c40 END
	// !DECL 0x00412b90 BEGIN
	/* 412B90 */ void SendPlayerHit(uchar slot, uchar owner, uchar direction, const CDSImage::Point* position);
	// !DECL 0x00412b90 END
	// !DECL 0x004125b0 BEGIN
	/* 4125B0 */ bool HasReachedDeathLimit(uchar slot) const;
	// !DECL 0x004125b0 END
	// !DECL 0x004128f0 BEGIN
	/* 4128F0 */ bool IsLocalPlayerSlot(uchar slot) const;
	// !DECL 0x004128f0 END
	// !DECL 0x00412720 BEGIN
	/* 412720 */ void CGame_InitPlayerSlotFromDefaults(int index);
	// !DECL 0x00412720 END
	// !DECL 0x00412760 BEGIN
	/* 412760 */ uchar CGame_GetSlotProfileByte(uchar index);
	// !DECL 0x00412760 END
	// !DECL 0x00412780 BEGIN
	/* 412780 */ void PrepareLobbySlots();
	// !DECL 0x00412780 END
    // !DECL 0x004125f0 BEGIN
    /* 4125F0 */ bool AllSlotsHaveState(uchar state) const;
    // !DECL 0x004125f0 END

	// !DECL 0x00412550 BEGIN
	/* 412550 */ uchar CGame_FindPlayerSlot(uchar player);
	// !DECL 0x00412550 END
	// !DECL 0x00412800 BEGIN
	/* 412800 */ void OnPlayerDestroyed(uint playerId);
	// !DECL 0x00412800 END
	// !DECL 0x00412da0 BEGIN
	/* 412DA0 */ void NotifyCountdown(bool send);
	// !DECL 0x00412da0 END
	// !DECL 0x00413120 BEGIN
	/* 413120 */ int CGame_FindScheduledEventIndexByKey(uchar high, uchar low);
	// !DECL 0x00413120 END
	// !DECL 0x00413160 BEGIN
	/* 413160 */ uchar* CGame_GetControlBindingTable(uchar player);
	// !DECL 0x00413160 END
	// !DECL 0x00413840 BEGIN
	/* 413840 */ bool CGame_RemoveScheduledEventByKey(uchar high, uchar low, uchar skipRemoval);
	// !DECL 0x00413840 END
	// !DECL 0x00413880 BEGIN
	/* 413880 */ ScheduledEvent* CGame_FindScheduledEventByKey(uchar high, uchar low);
	// !DECL 0x00413880 END
	// !DECL 0x004138b0 BEGIN
	/* 4138B0 */ void SendOpposingEvent(uchar team, uchar player, bool remote);
	// !DECL 0x004138b0 END
	// !DECL 0x00413b90 BEGIN
	/* 413B90 */ void SendChat(uchar color, const CDsString& text, IDSEventHandler* exclude);
	// !DECL 0x00413b90 END
	// !DECL 0x004144f0 BEGIN
	/* 4144F0 */ void DeferTeamScoreEvent(uchar team, uchar player, uint delayMs, bool remote);
	// !DECL 0x004144f0 END
	// !DECL 0x00414550 BEGIN
	/* 414550 */ void SendTeamScoreEvent(uchar team, uchar player, bool remote);
	// !DECL 0x00414550 END
	// !DECL 0x00414c60 BEGIN
	/* 414C60 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00414c60 END
	// !DECL 0x00414ca0 BEGIN
	/* 414CA0 */ virtual ~CGame();
	// !DECL 0x00414ca0 END
	// !DECL 0x00415220 BEGIN
	/* 415220 */ void RebuildLevelList(const CDsString* names, int count);
	// !DECL 0x00415220 END
	// !DECL 0x00415290 BEGIN
	/* 415290 */ void CGame_ProcessNetMessage(uint sender, uchar* message, uint length);
	// !DECL 0x00415290 END
    // !DECL 0x00413180 BEGIN
    /* 413180 */ void EndRound(bool notify, ushort command);
    // !DECL 0x00413180 END
    // !DECL 0x00412a00 BEGIN
    /* 412A00 */ void SendCountdown(ushort seconds);
    // !DECL 0x00412a00 END

    // !DECL 0x004137b0 BEGIN
    /* 4137B0 */ void ShowConnectingDialog();
    // !DECL 0x004137b0 END
    // !DECL 0x00413030 BEGIN
    /* 413030 */ ushort DoModalChild(CDSView* child, bool processNetwork);
    // !DECL 0x00413030 END
	// !DECL 0x00413ce0 BEGIN
	/* 413CE0 */ void CGame_StartGame();
	// !DECL 0x00413ce0 END
	// !DECL 0x00414170 BEGIN
	/* 414170 */ void PickSession(GUID& instance);
	// !DECL 0x00414170 END
	// !DECL 0x00414280 BEGIN
	/* 414280 */ CScoreItem* CGame_GetOrCreateLevelScore();
	// !DECL 0x00414280 END
    // !DECL 0x00413940 BEGIN
    /* 413940 */ CLevelScore* FindLevelScore();
    // !DECL 0x00413940 END
	// !DECL 0x00414790 BEGIN
	/* 414790 */ void ShowLobby();
	// !DECL 0x00414790 END
	// !DECL 0x00412850 BEGIN
	/* 412850 */ void CopyScoreBlockToSlot(uchar slot, uint score, const uint* scoreBySlot);
	// !DECL 0x00412850 END
};
STATIC_ASSERT(sizeof(CGame) == 0x228);

#endif
