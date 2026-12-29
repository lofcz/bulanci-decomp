#pragma once

#include "CDsString.h"
#include "CDynPtrArray.h"
#include "CDSChain.h"
#include "IDSStream.h"
#include "IDSStorage.h"
#include "GameEvent.h"

#pragma pack(push, 1)
struct GamePeer {
    enum State { InLobby, LoadingLevel, LevelReady };
    uint playerId;
    uchar version;
    uchar firstLocalPlayer;
    uchar localPlayerCount;
    uchar state;
    uint roundProgress;
    uchar pauseState;
};

struct CBulanciConfigStore : GamePeer {
    enum { CurrentVersion = 0xb4, BindingCount = 6, ActionCount = GameAction::Count, DefaultProfileCount = 4 };
    enum LobbyOption { JoinGame, PlayerCountIndex, LocalCountIndex, Provider, LobbyOptionCount };
    enum Protocol { TcpIp, Ipx };
    enum GameType { ScoreLimit, TimeLimit, DeathLimit, GameTypeCount };
    enum WeaponMode { BasicWeapons, AllWeapons };
    struct RoundSettings {
        uchar gameType;
        uchar weaponMode;
        uint scoreLimits[GameTypeCount];
    };

    struct Level {
        uint key;
        int sortOrder;
        CDsString title;
        CDSStreamReference<IDSStorage> storage;
        CDsString name;

        ~Level();
    };

    CBulanciConfigStore();
    struct ControlProfile { uchar keys[ActionCount]; };
    void BuildLevelResourceTable();
    static int __cdecl CompareLevels(const void* first, const void* second);
    void ClearProfiles();
    void SaveConfigToRegistry();
    void ClearLevels();
    void EnumerateLevelScripts(IDSStorage* storage);
    void InstallFactoryDefaults();
    ~CBulanciConfigStore();
    void LoadConfigFromRegistry();
    struct Binding {
        uchar color;
        uchar profile;
        CDsString name;
    };

    Binding bindings[BindingCount];
    uchar lobby[LobbyOptionCount];
    CDynPtrArray levels;
    CDsString levelName;
    int audioBalance;
    int legacyAudioSetting;
    int historyPage;
    bool supportsWeaponMode;
    RoundSettings round;
    CDSChain levelScores;
    bool loaded;
    CDynPtrArray profiles;
    Level* LevelAt(uint index) const { return static_cast<Level*>(levels.entries[index]); }
    int ProfileCount() const { return profiles.size; }
    ControlProfile* ProfileAt(uint index) const { return static_cast<ControlProfile*>(profiles.entries[index]); }
};
#pragma pack(pop)

STATIC_ASSERT(sizeof(GamePeer) == 13);
STATIC_ASSERT(sizeof(CBulanciConfigStore::RoundSettings) == 14);
STATIC_ASSERT(sizeof(CBulanciConfigStore::Binding) == 6);
STATIC_ASSERT(sizeof(CBulanciConfigStore) == 0x89);
