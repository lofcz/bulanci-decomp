#ifndef _C_GAME
#define _C_GAME

#include <globals.h>
#include <Guiddef.h>
#include "GameEvent.h"
#include "CDynPtrArray.h"
#include "CDSImage.h"
#include "CDSUpdatedItem.h"
#include "CDsString.h"
#include "CDSStreams.h"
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
    enum Timer {
        NetworkTimer, SessionListTimer, CountdownTimer, ImmediateTimer,
        RoundTimer, MinuteTimer, BonusKeyTimer, KeyboardTimer, TimerCount
    };
    enum { FirstLevelResource = 100000, WeaponModeVersion = 11 };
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
    typedef CBulanciConfigStore::RoundSettings RoundSettings;
    typedef GamePeer Slot;
    struct Player {
        uchar color;
        uchar profile;
        CDsString name;
        Slot* slot;
        uint score;
        uint scoreBySlot[GameSlot::PlayerCount];
        int deathCount;
        uchar eliminationOrder;
    };
    struct JoinMessage {
        uchar type, version, playerCount;
        int levelCount;
        char reserved[35];
        char levels[0x4000 - 42];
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
    CLevelNameList levelNames;
    CDsString level;
    CBulanciConfigStore::Level* selectedLevel;
    uint seed;
    uchar playerCount;
    uchar joinedPlayers;
    uchar slotCount;
    uchar localSlot;
    Player players[GameSlot::PlayerCount];
    Slot slots[GameSlot::PlayerCount];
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
    CDynPtrArray bonusTimers;
    CDirectKeyb* keyboard;
    bool roundActive;
    bool bufferingMessages;
    ushort countdown;
    char bonusKeys[20];
    uint bonusKeyCount;
public:
    enum { ClassId = 0x7e0 };
    // !DECL 0x00412520 BEGIN
    void BeginMessageBuffering();
    // !DECL 0x00412520 END
    // !DECL 0x004129c0 BEGIN
    void StartCountdown();
    // !DECL 0x004129c0 END
    // !DECL 0x00412fa0 BEGIN
    void CollectPauseTimers(CDynPtrArray* entries);
    // !DECL 0x00412fa0 END
    // !DECL 0x00415f80 BEGIN
    void DrainRecordedNetMessages();
    // !DECL 0x00415f80 END
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    // !DECL 0x00416030 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x00416030 END
    // !DECL 0x00413510 BEGIN
    void ResetForLobby();
    // !DECL 0x00413510 END
    // !DECL 0x004130e0 BEGIN
    void ClearSchedulerChildren();
    // !DECL 0x004130e0 END
    // !DECL 0x00412460 BEGIN
    void TeardownNetworkSession();
    // !DECL 0x00412460 END
    // !DECL 0x00414a80 BEGIN
    CGame();
    // !DECL 0x00414a80 END
    // !DECL 0x00415ef0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00415ef0 END
    // !DECL 0x00412df0 BEGIN
    void SendCustomScriptPayload(IDSStream* stream);
    // !DECL 0x00412df0 END
    // !DECL 0x00412c70 BEGIN
    void NotifyPlayerColor(uchar player, IDSEventHandler* except, bool send);
    // !DECL 0x00412c70 END
    // !DECL 0x00412cd0 BEGIN
    void NotifyGameType(IDSEventHandler* except, bool send);
    // !DECL 0x00412cd0 END
    // !DECL 0x00412d40 BEGIN
    void NotifyGameOption(IDSEventHandler* except, bool send);
    // !DECL 0x00412d40 END
    // !DECL 0x00412e90 BEGIN
    void SetPlayerColor(uchar player, uchar color, IDSEventHandler* except);
    // !DECL 0x00412e90 END
    // !DECL 0x00412ed0 BEGIN
    void SetGameType(uchar gameType, uint value, IDSEventHandler* except);
    // !DECL 0x00412ed0 END
    // !DECL 0x00412f10 BEGIN
    void SetGameOption(uchar option, IDSEventHandler* except);
    // !DECL 0x00412f10 END
    // !DECL 0x004139b0 BEGIN
    void NotifyPlayerName(uchar player, IDSEventHandler* except, bool send);
    // !DECL 0x004139b0 END
    // !DECL 0x00413a80 BEGIN
    void SetPlayerName(uchar player, CDsString name, IDSEventHandler* except);
    // !DECL 0x00413a80 END
    // !DECL 0x00414340 BEGIN
    void NotifySelectedLevel(IDSEventHandler* except, bool send);
    // !DECL 0x00414340 END
    // !DECL 0x00414420 BEGIN
    void SetSelectedLevel(CDsString name, IDSEventHandler* except);
    // !DECL 0x00414420 END
    // !DECL 0x00413560 BEGIN
    CBulanciConfigStore::Level* FindResourceByName(CDsString name);
    // !DECL 0x00413560 END
    // !DECL 0x00413b20 BEGIN
    CDSObject* GetResource(uint id);
    // !DECL 0x00413b20 END
    // !DECL 0x00413200 BEGIN
    static ColorSeed CopyDefaultPaletteSeed(int team);
    // !DECL 0x00413200 END
    // !DECL 0x00413220 BEGIN
    static void BuildPaletteLut(uint* palette, ColorSeed tint);
    // !DECL 0x00413220 END
    // !DECL 0x00413c50 BEGIN
    static void BuildTeamPaletteLut(uint* palette, int team);
    // !DECL 0x00413c50 END
    // !DECL 0x00412490 BEGIN
    uchar GetMaxAmmoForKind(uchar kind) const;
    // !DECL 0x00412490 END
    // !DECL 0x00412930 BEGIN
    uchar GetPlayerColor(uchar slot) const;
    // !DECL 0x00412930 END
    // !DECL 0x00412910 BEGIN
    const CDsString& GetPlayerName(uchar slot) const;
    // !DECL 0x00412910 END
    // !DECL 0x00412b60 BEGIN
    void SendPlayerFire(uchar slot);
    // !DECL 0x00412b60 END
    bool HasNetwork() const { return network != 0; }
    uint RandomSeed() const { return seed; }
    // !DECL 0x00412640 BEGIN
    uchar FirstBindingIndex() const;
    // !DECL 0x00412640 END
    uchar FirstLocalPlayer() const { return config.firstLocalPlayer; }
    uchar LocalPlayerCount() const { return config.localPlayerCount; }
    uchar PlayerCount() const { return playerCount; }
    bool IsCommitted() const { return config.supportsWeaponMode; }
    CBulanciConfigStore& Settings() { return config; }
    CBulanciConfigStore::Level* GetLevel(int index) {
        return FindResourceByName(levelNames.entries[index]);
    }
    uchar* LobbySettings() { return config.lobby; }
    // !DECL 0x00412660 BEGIN
    uchar GetModeAndScoreLimit(uint& limit) const;
    // !DECL 0x00412660 END
    // !DECL 0x004128a0 BEGIN
    void SetPlayerDeathCount(uchar slot, int deaths);
    // !DECL 0x004128a0 END
    // !DECL 0x004127d0 BEGIN
    void ThrowPendingException();
    // !DECL 0x004127d0 END
    // !DECL 0x00413620 BEGIN
    void LoadLocalPlayerBindings();
    // !DECL 0x00413620 END
    // !DECL 0x00413390 BEGIN
    bool AppendKeyToInputBuffer(uchar key, bool pressed);
    // !DECL 0x00413390 END
    // !DECL 0x00414640 BEGIN
    void SyncLobbySettings();
    // !DECL 0x00414640 END
    // !DECL 0x00414dd0 BEGIN
    void OpenNetworkSession();
    // !DECL 0x00414dd0 END
    // !DECL 0x00412680 BEGIN
    int GetPlayerScoreForMode(uchar slot) const;
    // !DECL 0x00412680 END
    // !DECL 0x004126e0 BEGIN
    int GetPlayerScoreForRanking(uchar slot) const;
    // !DECL 0x004126e0 END
    // !DECL 0x00414250 BEGIN
    void SetCommStream(IDSStream* stream);
    // !DECL 0x00414250 END
    // !DECL 0x00412590 BEGIN
    uchar GetPlayerMidGameStatus(uchar slot) const;
    // !DECL 0x00412590 END
    // !DECL 0x00412a40 BEGIN
    void SendPickup(uchar slot, uchar kind);
    // !DECL 0x00412a40 END
    // !DECL 0x00412990 BEGIN
    void SendSpecialPickup(uchar slot);
    // !DECL 0x00412990 END
    // !DECL 0x00412a80 BEGIN
    void SendPickup(uchar slot, uchar kind, uchar itemSlot);
    // !DECL 0x00412a80 END
    // !DECL 0x00412bf0 BEGIN
    void SendRespawn(uchar slot, uchar direction, const CDSImage::Point* position);
    // !DECL 0x00412bf0 END
    // !DECL 0x00412950 BEGIN
    void SendSpecialPickupSpawn(const RECT* bounds);
    // !DECL 0x00412950 END
    // !DECL 0x00412ac0 BEGIN
    void SendPickupSpawn(uchar kind, uchar slot, const RECT* bounds);
    // !DECL 0x00412ac0 END
    // !DECL 0x004124a0 BEGIN
    void SetLocalMidGameStatus(uchar status);
    // !DECL 0x004124a0 END
    // !DECL 0x00412b10 BEGIN
    void SendPlayerState(uchar slot, uchar state, const RECT* bounds);
    // !DECL 0x00412b10 END
    // !DECL 0x00412c40 BEGIN
    void SendReload(uchar slot);
    // !DECL 0x00412c40 END
    // !DECL 0x00412b90 BEGIN
    void SendPlayerHit(uchar slot, uchar owner, uchar direction, const CDSImage::Point* position);
    // !DECL 0x00412b90 END
    // !DECL 0x004125b0 BEGIN
    bool HasReachedDeathLimit(uchar slot) const;
    // !DECL 0x004125b0 END
    // !DECL 0x004128f0 BEGIN
    bool IsLocalPlayerSlot(uchar slot) const;
    // !DECL 0x004128f0 END
    // !DECL 0x00412720 BEGIN
    void CGame_InitPlayerSlotFromDefaults(int index);
    // !DECL 0x00412720 END
    // !DECL 0x00412760 BEGIN
    uchar CGame_GetSlotProfileByte(uchar index);
    // !DECL 0x00412760 END
    // !DECL 0x00412780 BEGIN
    void PrepareLobbySlots();
    // !DECL 0x00412780 END
    // !DECL 0x004125f0 BEGIN
    bool AllSlotsHaveState(uchar state) const;
    // !DECL 0x004125f0 END

    // !DECL 0x00412550 BEGIN
    uchar CGame_FindPlayerSlot(uchar player);
    // !DECL 0x00412550 END
    // !DECL 0x00412800 BEGIN
    void OnPlayerDestroyed(uint playerId);
    // !DECL 0x00412800 END
    // !DECL 0x00412da0 BEGIN
    void NotifyCountdown(bool send);
    // !DECL 0x00412da0 END
    // !DECL 0x00413120 BEGIN
    int CGame_FindScheduledEventIndexByKey(uchar high, uchar low);
    // !DECL 0x00413120 END
    // !DECL 0x00413160 BEGIN
    uchar* CGame_GetControlBindingTable(uchar player);
    // !DECL 0x00413160 END
    // !DECL 0x00413840 BEGIN
    bool CGame_RemoveScheduledEventByKey(uchar high, uchar low, uchar skipRemoval);
    // !DECL 0x00413840 END
    // !DECL 0x00413880 BEGIN
    ScheduledEvent* CGame_FindScheduledEventByKey(uchar high, uchar low);
    // !DECL 0x00413880 END
    // !DECL 0x004138b0 BEGIN
    void SendOpposingEvent(uchar team, uchar player, bool remote);
    // !DECL 0x004138b0 END
    // !DECL 0x00413b90 BEGIN
    void SendChat(uchar color, const CDsString& text, IDSEventHandler* exclude);
    // !DECL 0x00413b90 END
    // !DECL 0x004144f0 BEGIN
    void DeferTeamScoreEvent(uchar team, uchar player, uint delayMs, bool remote);
    // !DECL 0x004144f0 END
    // !DECL 0x00414550 BEGIN
    void SendTeamScoreEvent(uchar team, uchar player, bool remote);
    // !DECL 0x00414550 END
    // !DECL 0x00414c60 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00414c60 END
    // !DECL 0x00414ca0 BEGIN
    virtual ~CGame();
    // !DECL 0x00414ca0 END
    // !DECL 0x00415220 BEGIN
    void RebuildLevelList(const CDsString* names, int count);
    // !DECL 0x00415220 END
    // !DECL 0x00415290 BEGIN
    void CGame_ProcessNetMessage(uint sender, uchar* message, uint length);
    // !DECL 0x00415290 END
    // !DECL 0x00413180 BEGIN
    void EndRound(bool notify, ushort command);
    // !DECL 0x00413180 END
    // !DECL 0x00412a00 BEGIN
    void SendCountdown(ushort seconds);
    // !DECL 0x00412a00 END

    // !DECL 0x004137b0 BEGIN
    void ShowConnectingDialog();
    // !DECL 0x004137b0 END
    // !DECL 0x00413030 BEGIN
    ushort DoModalChild(CDSView* child, bool processNetwork);
    // !DECL 0x00413030 END
    // !DECL 0x00413ce0 BEGIN
    void CGame_StartGame();
    // !DECL 0x00413ce0 END
    // !DECL 0x00414170 BEGIN
    void PickSession(GUID& instance);
    // !DECL 0x00414170 END
    // !DECL 0x00414280 BEGIN
    CScoreItem* CGame_GetOrCreateLevelScore();
    // !DECL 0x00414280 END
    // !DECL 0x00413940 BEGIN
    CLevelScore* FindLevelScore();
    // !DECL 0x00413940 END
    // !DECL 0x00414790 BEGIN
    void ShowLobby();
    // !DECL 0x00414790 END
    // !DECL 0x00412850 BEGIN
    void CopyScoreBlockToSlot(uchar slot, uint score, const uint* scoreBySlot);
    // !DECL 0x00412850 END
};
STATIC_ASSERT(sizeof(CGame) == 0x228);

#endif
