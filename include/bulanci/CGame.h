#pragma once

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
class CGaming;
class IDSStream;

class CGame : public CDSObject, public IDSUpdated, public IDSSubject {
    friend class CBulanek;
    friend class CBulanci;
    friend class CStartGame2;
    friend class CScore;
    friend class CGaming;
    friend class CChatEdit;
    enum SessionState {
        Inactive, Joining, WaitingForPlayers, Configuring, WaitingForLevel, CountingDown, Playing
    };
    enum Timer {
        NetworkTimer, SessionListTimer, CountdownTimer, ImmediateTimer,
        RoundTimer, MinuteTimer, BonusKeyTimer, KeyboardTimer, TimerCount
    };
    enum { FirstLevelResource = 100000, WeaponModeVersion = 11 };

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
#pragma pack(pop)
    typedef IDSUpdated::EventSlot ScheduledEvent;
    STATIC_ASSERT(sizeof(Player) == 0x23);
    STATIC_ASSERT(sizeof(Slot) == 0x0d);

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

    CGaming* CurrentArena() const;
    bool HasBufferedMessages() { return bufferedMessages.TellPosition() != bufferedMessages.GetSize(); }
    ScheduledEvent* BonusTimerAt(int index) const { return static_cast<ScheduledEvent*>(bonusTimers[index]); }
public:
    enum { ClassId = 0x7e0 };
    void BeginMessageBuffering();
    void StartCountdown();
    void CollectPauseTimers(CDynPtrArray* entries);
    void DrainRecordedNetMessages();
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual void OnTimer(uint index);
    void ResetForLobby();
    void ClearSchedulerChildren();
    void TeardownNetworkSession();
    CGame();
    static void* __cdecl CreateObject();
    void SendCustomScriptPayload(IDSStream* stream);
    void NotifyPlayerColor(uchar player, IDSEventHandler* except, bool send);
    void NotifyGameType(IDSEventHandler* except, bool send);
    void NotifyGameOption(IDSEventHandler* except, bool send);
    void SetPlayerColor(uchar player, uchar color, IDSEventHandler* except);
    void SetGameType(uchar gameType, uint value, IDSEventHandler* except);
    void SetGameOption(uchar option, IDSEventHandler* except);
    void NotifyPlayerName(uchar player, IDSEventHandler* except, bool send);
    void SetPlayerName(uchar player, CDsString name, IDSEventHandler* except);
    void NotifySelectedLevel(IDSEventHandler* except, bool send);
    void SetSelectedLevel(CDsString name, IDSEventHandler* except);
    CBulanciConfigStore::Level* FindResourceByName(CDsString name);
    CDSObject* GetResource(uint id);
    enum { PlayerColorCount = 8, VampireColor = 7, VampireTint = 0x5f5f5f };
    static void ClearTeamPalette(uint* palette) {
        for (int i = 0; i < CDSRasterBlit::MaxPaletteEntries; ++i)
            palette[i] = 0xffffffff;
    }
    static CDSColor GetPlayerTint(int team);
    static void BuildPaletteLut(uint* palette, CDSColor tint);
    static void BuildTeamPaletteLut(uint* palette, int team);
    uchar GetMaxAmmoForKind(uchar kind) const;
    uchar GetPlayerColor(uchar slot) const;
    const CDsString& GetPlayerName(uchar slot) const;
    void SendPlayerFire(uchar slot);
    bool HasNetwork() const { return network != 0; }
    bool IsHost() const { return config.firstLocalPlayer == 0; }
    uint RandomSeed() const { return seed; }
    uchar FirstBindingIndex() const;
    uchar FirstLocalPlayer() const { return config.firstLocalPlayer; }
    uchar LocalPlayerCount() const { return config.localPlayerCount; }
    uchar PlayerCount() const { return playerCount; }
    uchar SlotCount() const { return slotCount; }
    uchar LocalSlot() const { return localSlot; }
    bool SupportsWeaponMode() const { return config.supportsWeaponMode; }
    CBulanciConfigStore& Settings() { return config; }
    CBulanciConfigStore::Level* GetLevel(int index) {
        return FindResourceByName(levelNames.entries[index]);
    }
    uchar* LobbySettings() { return config.lobby; }
    uchar GetModeAndScoreLimit(uint& limit) const;
    void SetPlayerDeathCount(uchar slot, int deaths);
    void ThrowPendingException();
    void LoadLocalPlayerBindings();
    bool AppendKeyToInputBuffer(uchar key, bool pressed);
    void SyncLobbySettings();
    void OpenNetworkSession();
    int GetPlayerScoreForMode(uchar slot) const;
    int GetPlayerScoreForRanking(uchar slot) const;
    void SetCommStream(IDSStream* stream);
    uchar GetPlayerMidGameStatus(uchar slot) const;
    void SendPickup(uchar slot, uchar kind);
    void SendSpecialPickup(uchar slot);
    void SendPickup(uchar slot, uchar kind, uchar itemSlot);
    void SendRespawn(uchar slot, uchar direction, const CDSImage::Point* position);
    void SendSpecialPickupSpawn(const RECT* bounds);
    void SendPickupSpawn(uchar kind, uchar slot, const RECT* bounds);
    void SetLocalMidGameStatus(uchar status);
    void SendPlayerState(uchar slot, uchar state, const RECT* bounds);
    void SendReload(uchar slot);
    void SendPlayerHit(uchar slot, uchar owner, uchar direction, const CDSImage::Point* position);
    bool HasReachedDeathLimit(uchar slot) const;
    bool IsLocalPlayerSlot(uchar slot) const;
    void CGame_InitPlayerSlotFromDefaults(int index);
    uchar CGame_GetSlotProfileByte(uchar index);
    void PrepareLobbySlots();
    bool AllSlotsHaveState(uchar state) const;

    uchar CGame_FindPlayerSlot(uchar player);
    void OnPlayerDestroyed(uint playerId);
    void NotifyCountdown(bool send);
    int CGame_FindScheduledEventIndexByKey(uchar bonus, uchar player);
    uchar* CGame_GetControlBindingTable(uchar player);
    bool CGame_RemoveScheduledEventByKey(uchar bonus, uchar player, uchar skipRemoval);
    ScheduledEvent* CGame_FindScheduledEventByKey(uchar bonus, uchar player);
    void SendOpposingEvent(uchar bonus, uchar player, bool remote);
    void SendChat(uchar color, const CDsString& text, IDSEventHandler* exclude);
    void DeferTeamScoreEvent(uchar bonus, uchar player, uint delayMs, bool remote);
    void SendTeamScoreEvent(uchar bonus, uchar player, bool remote);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CGame();
    void RebuildLevelList(const CDsString* names, int count);
    void CGame_ProcessNetMessage(uint sender, uchar* message, uint length);
    void EndRound(bool notify, ushort command);
    void SendCountdown(ushort seconds);

    void ShowConnectingDialog();
    ushort DoModalChild(CDSView* child, bool processNetwork);
    void CGame_StartGame();
    void PickSession(GUID& instance);
    CScoreItem* CGame_GetOrCreateLevelScore();
    CLevelScore* FindLevelScore();
    void ShowLobby();
    void CopyScoreBlockToSlot(uchar slot, uint score, const uint* scoreBySlot);
};
STATIC_ASSERT(sizeof(CGame) == 0x228);
