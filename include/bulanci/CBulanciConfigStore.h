#pragma once

#include "CDsString.h"
#include "CDynPtrArray.h"
#include "CDSChain.h"
#include "IDSStream.h"
#include "IDSStorage.h"
#include "GameEvent.h"
#include "DirectPlay.h"

#pragma pack(push, 1)
struct GamePeer {
    enum State { InLobby, LoadingLevel, LevelReady };
    DPID playerId;
    uchar version;
    uchar firstLocalPlayer;
    uchar localPlayerCount;
    uchar state;
    uint roundProgress;
    uchar pauseState;
};

struct CBulanciConfigStore : GamePeer {
    enum { CurrentVersion = 0xb4, ActionCount = GameAction::Count, DefaultProfileCount = 4 };
    enum { MaxLocalPlayers = 3 };
    enum BindingOffset { Solo = 0, Pair = Solo + 1, Trio = Pair + 2, BindingCount = Trio + MaxLocalPlayers };
    enum { ConfigBufferSize = 4096, ConfigBufferGrowth = 2048 };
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
        enum Global { Title, SortOrder, Guid };
        enum { CzechLanguage = 1 };
        uint key;
        int sortOrder;
        CDsString title;
        CDSReference<IDSStorage> storage;
        CDsString guid;

        ~Level();
    };

    struct ControlProfile { uchar keys[ActionCount]; };

    struct Binding {
        uchar color;
        uchar profile;
        CDsString name;
    };

    Binding bindings[BindingCount];
    uchar lobby[LobbyOptionCount];
    CDynPtrArray levels;
    CDsString levelGuid;
    int audioBalance;
    int legacyAudioSetting;
    int historyPage;
    bool supportsWeaponMode;
    RoundSettings round;
    CDSChain levelScores;
    bool loaded;
    CDynPtrArray profiles;

    CBulanciConfigStore();
    ~CBulanciConfigStore();
    void InstallFactoryDefaults();
    void LoadConfigFromRegistry();
    void SaveConfigToRegistry();
    void ClearProfiles();
    void ClearLevels();
    void BuildLevelResourceTable();
    void EnumerateLevelScripts(IDSStorage* storage);
    static int __cdecl CompareLevels(const void* first, const void* second);
    Level* LevelAt(uint index) const { return static_cast<Level*>(levels[index]); }
    int ProfileCount() const { return profiles.size; }
    ControlProfile* ProfileAt(uint index) const { return static_cast<ControlProfile*>(profiles[index]); }
};
#pragma pack(pop)

STATIC_ASSERT(sizeof(GamePeer) == 13);
STATIC_ASSERT(sizeof(CBulanciConfigStore::RoundSettings) == 14);
STATIC_ASSERT(sizeof(CBulanciConfigStore::Binding) == 6);
STATIC_ASSERT(sizeof(CBulanciConfigStore) == 0x89);
