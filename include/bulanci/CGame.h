#pragma once

#include <globals.h>
#include <Guiddef.h>
#include "GameEvent.h"
#include "PlayerColor.h"
#include "CDynPtrArray.h"
#include "CDSImage.h"
#include "IDSUpdated.h"
#include "CDsString.h"
#include "CDSStreams.h"
#include "IDSSubject.h"
#include "CBulanciConfigStore.h"
#include "CLevelGuidList.h"
#include "CDSHeapBuffer.h"

class CDSApp;
class CDSDirectPlay;
class CDSException;
class CDSView;
class CDirectKeyb;
class CGaming;
class CLevelScore;
class CScoreItem;
class IDSStream;

class CGame : public CDSObject, public IDSUpdated, public IDSSubject {
    static CDSInterfaceLink updatedLink;
    static CDSInterfaceLink subjectLink;

    enum SessionState : uchar {
        Inactive, Joining, WaitingForPlayers, Configuring, WaitingForLevel, CountingDown, Playing
    };
    enum Timer {
        NetworkTimer, SessionListTimer, CountdownTimer, ImmediateTimer,
        RoundTimer, MinuteTimer, BonusKeyTimer, KeyboardTimer, TimerCount
    };
    enum { FirstLevelResource = 100000, WeaponModeVersion = 11 };

#pragma pack(push, 1)
    struct Player {
        enum { NotEliminated = GameSlot::PlayerCount };

        uchar color;
        uchar profile;
        CDsString name;
        GamePeer* peer;
        uint kills;
        uint killsByVictim[GameSlot::PlayerCount];
        int deathCount;
        uchar eliminationOrder;
    };
#pragma pack(pop)
    typedef IDSUpdated::EventSlot ScheduledEvent;
    C_ASSERT(sizeof(Player) == 0x23);

    SessionState sessionState;
    CBulanciConfigStore config;
    CLevelGuidList levelGuids;
    CDsString levelGuid;
    CBulanciConfigStore::Level* selectedLevel;
    uint seed;
    uchar playerCount;
    uchar joinedPlayers;
    uchar peerCount;
    uchar localPeer;
    Player players[GameSlot::PlayerCount];
    GamePeer peers[GameSlot::PlayerCount];
    CBulanciConfigStore::RoundSettings round;
    CDSStreamRef commStream;
    CDSEasyMemStream bufferedMessages;
    CDSDirectPlay* network;
    CDSHeapBuffer receiveBuffer;
    DWORD receiveCapacity;
    uchar countdownStep;
    uchar nextEliminationOrder;
    CDSApp* app;
    CDSException* pendingException;
    CDSView* modalChild;
    CDynPtrArray bonusTimers;
    CDirectKeyb* keyboard;
    bool roundActive;
    bool bufferingMessages;
    ushort remainingSeconds;
    char bonusKeys[20];
    uint bonusKeyCount;

    CGaming* CurrentArena() const;
    bool IsArenaOpen() const;
    int DeathLimit() const {
        return static_cast<int>(round.scoreLimits[CBulanciConfigStore::DeathLimit]);
    }
    template<class Message>
    void BroadcastPacket(const Message& packet);
    void SuspendActiveTimer(uint index) {
        if (!GetEventSlot(index)->IsSuspended())
            SuspendSlot(index);
    }
    bool HasBufferedMessages() { return bufferedMessages.TellPosition() != bufferedMessages.GetSize(); }
    ScheduledEvent* BonusTimerAt(int index) const { return bonusTimers.Get<ScheduledEvent>(index); }

public:
    enum { ClassId = 0x7e0 };
    static ClassRegEntry classInfo;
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
    void NotifyWeaponMode(IDSEventHandler* except, bool send);
    void SetPlayerColor(uchar player, uchar color, IDSEventHandler* except);
    void SetGameType(CBulanciConfigStore::GameType gameType, uint value, IDSEventHandler* except);
    void SetWeaponMode(CBulanciConfigStore::WeaponMode mode, IDSEventHandler* except);
    void NotifyPlayerName(uchar player, IDSEventHandler* except, bool send);
    void SetPlayerName(uchar player, CDsString name, IDSEventHandler* except);
    void NotifySelectedLevel(IDSEventHandler* except, bool send);
    void SetSelectedLevel(CDsString guid, IDSEventHandler* except);
    CBulanciConfigStore::Level* FindLevelByGuid(CDsString guid);
    CDSObject* GetResource(uint id);
    enum {
        PlayerColorCount = PlayerColor::Count,
        VampireColor = PlayerColor::Black,
        VampireTint = PlayerColor::BlackTint
    };
    static void ClearTeamPalette(uint* palette) {
        for (int i = 0; i < CDSRasterBlit::MaxPaletteEntries; ++i)
            palette[i] = ~0u;
    }
    static CDSColor GetPlayerTint(int team);
    static void ApplyPlayerTint(uint* palette, CDSColor tint);
    static void BuildPlayerPalette(uint* palette, int team);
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
    uchar PeerCount() const { return peerCount; }
    uchar LocalPeer() const { return localPeer; }
    bool SupportsWeaponMode() const { return config.supportsWeaponMode; }
    CBulanciConfigStore& Settings() { return config; }
    const CBulanciConfigStore::RoundSettings& GetRoundSettings() const { return round; }
    const CDsString& LevelGuid() const { return levelGuid; }
    int LevelCount() const { return levelGuids.count; }
    CBulanciConfigStore::Level* GetLevel(int index) { return FindLevelByGuid(levelGuids.entries[index]); }
    CBulanciConfigStore::LobbyOptions* LobbySettings() { return &config.lobby; }
    CBulanciConfigStore::GameType GetModeAndScoreLimit(uint& limit) const;
    void SetPlayerDeathCount(uchar slot, int deaths);
    int GetPlayerDeathCount(uchar slot) const { return players[slot].deathCount; }
    uint GetPlayerKills(uchar slot) const { return players[slot].kills; }
    uint GetPlayerKills(uchar slot, uchar victim) const { return players[slot].killsByVictim[victim]; }
    void ThrowPendingException();
    void LoadLocalPlayerBindings();
    bool AppendKeyToInputBuffer(uchar key, bool pressed);
    void SyncLobbySettings();
    void OpenNetworkSession();
    int GetPlayerScoreForMode(uchar slot) const;
    int GetPlayerScoreForRanking(uchar slot) const;
    void SetCommStream(IDSStream* stream);
    bool IsPeerPaused(uchar peer) const;
    void SendWeaponSelection(uchar slot, uchar kind);
    void SendSpecialPickup(uchar slot);
    void SendPickup(uchar player, uchar kind, uchar itemSlot);
    void SendRespawn(uchar slot, uchar direction, const CDSImage::Point* position);
    void SendSpecialPickupSpawn(const RECT* bounds);
    void SendPickupSpawn(uchar kind, uchar itemSlot, const RECT* bounds);
    void SetLocalPauseState(bool paused);
    void SendPlayerState(uchar slot, uchar state, const RECT* bounds);
    void SendReload(uchar slot);
    void SendPlayerHit(uchar victim, uchar attacker, uchar flags, const CDSImage::Point* position);
    bool HasReachedDeathLimit(uchar slot) const;
    bool IsLocalPlayerSlot(uchar slot) const;
    void InitPeerFromConfig(int index);
    uchar GetPeerVersion(uchar index);
    void PrepareLobbySlots();
    bool AllPeersInState(GamePeer::State state) const;

    uchar FindPeerForPlayer(uchar player);
    void OnPlayerDestroyed(DPID playerId);
    void NotifyCountdown(bool send);
    int FindBonusTimerIndex(GameBonus::Kind bonus, uchar player);
    uchar* GetPlayerKeys(uchar player);
    bool RemoveBonusTimer(GameBonus::Kind bonus, uchar player, bool remote);
    ScheduledEvent* FindBonusTimer(GameBonus::Kind bonus, uchar player);
    void EndBonus(GameBonus::Kind bonus, uchar player, bool remote);
    void SendChat(uchar player, const CDsString& text, IDSEventHandler* exclude);
    void ScheduleBonusExpiration(GameBonus::Kind bonus, uchar player, uint delayMs, bool remote);
    void StartBonus(GameBonus::Kind bonus, uchar player, bool remote);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CGame();
    void RebuildLevelList(const CDsString* guids, int count);
    void ProcessNetworkMessage(DPID sender, const void* message, DWORD length);
    void EndRound(bool notify, ushort command);
    void SendCountdown(ushort seconds);

    void ShowConnectingDialog();
    ushort DoModalChild(CDSView* child, bool processNetwork);
    void StartGame();
    void PickSession(GUID& instance);
    CScoreItem* RecordLevelScore();
    CLevelScore* FindLevelScore();
    void ShowLobby();
    void CopyScoreBlockToSlot(uchar slot, uint kills, const uint* killsByVictim);
};
C_ASSERT(sizeof(CGame) == 0x228);
