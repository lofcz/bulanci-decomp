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
    enum { CompatibilityVersion = 180, FirstWeaponModeVersion = 11 };
    enum State : uchar { InLobby = 0, LevelReady = 2 };
    DPID playerId;
    uchar version;
    uchar firstLocalPlayer;
    uchar localPlayerCount;
    State state;
    uint roundProgress;
    bool paused;
};

struct CBulanciConfigStore : GamePeer {
    enum { ActionCount = GameAction::Count, MaxLocalPlayers = 3 };
    enum BindingOffset { Solo = 0, Pair = Solo + 1, Trio = Pair + 2, BindingCount = Trio + MaxLocalPlayers };
    enum SessionMode : uchar { CreateGame, JoinGame };
    enum Protocol : uchar { TcpIp, Ipx };
    enum GameType : uchar { ScoreLimit, TimeLimit, DeathLimit, GameTypeCount };
    enum WeaponMode : uchar { BasicWeapons, AllWeapons };

    struct LobbyOptions {
        SessionMode sessionMode;
        uchar playerCountIndex;
        uchar localCountIndex;
        Protocol provider;

        bool IsLocalGame() const {
            return sessionMode == CreateGame && playerCountIndex == localCountIndex;
        }
    };

    struct RoundSettings {
        GameType gameType;
        WeaponMode weaponMode;
        uint scoreLimits[GameTypeCount];

        GameType GetGameType(uint& limit) const {
            limit = scoreLimits[gameType];
            return gameType;
        }

        void SetGameType(GameType type, const uint& limit) {
            gameType = type;
            scoreLimits[gameType] = limit;
        }
    };

    struct Level {
        uint key;
        int version;
        CDsString title;
        CDSReference<IDSStorage> storage;
        CDsString guid;

        ~Level();
    };

    struct ControlProfile {
        uchar keys[ActionCount];
    };

    struct Binding {
        uchar color;
        uchar profile;
        CDsString name;
    };

    Binding bindings[BindingCount];
    LobbyOptions lobby;

private:
    CDynPtrArray levels;

public:
    CDsString lastLevelGuid;
    int audioBalance;

private:
    int passThroughSetting;

public:
    int historyPage;
    bool supportsWeaponMode;
    RoundSettings round;
    CDSChain levelScores;

private:
    bool loaded;
    CDynPtrArray profiles;

    enum DefaultProfile { ArrowKeys, ESDFKeys, IJKLKeys, NumpadKeys, DefaultProfileCount };
    enum { ConfigBufferSize = 4096, ConfigBufferGrowth = 2048 };

    static const wchar_t* configValueName;
    static ControlProfile defaultProfiles[DefaultProfileCount];
    static uchar defaultPlayerColors[BindingCount];
    static uchar defaultProfileIndices[BindingCount];
    static const wchar_t* defaultPlayerNames[BindingCount];
    static const wchar_t* emptyText;
    static const wchar_t defaultLevelGuid[];

    void InstallFactoryDefaults();
    void LoadConfigFromRegistry();
    void SaveConfigToRegistry();
    void ClearProfiles();
    int ProfileCount() const { return profiles.size; }
    void ClearLevels();
    void EnumerateLevelScripts(IDSStorage* storage);
    static int __cdecl CompareLevels(const void* first, const void* second);

public:
    CBulanciConfigStore();
    ~CBulanciConfigStore();
    void BuildLevelResourceTable();
    int LevelCount() const { return levels.size; }
    Level* LevelAt(uint index) const { return static_cast<Level*>(levels[index]); }
    ControlProfile* ProfileAt(uint index) const { return static_cast<ControlProfile*>(profiles[index]); }
};
#pragma pack(pop)

C_ASSERT(sizeof(GamePeer) == 13);
C_ASSERT(sizeof(CBulanciConfigStore::LobbyOptions) == 4);
C_ASSERT(sizeof(CBulanciConfigStore::RoundSettings) == 14);
C_ASSERT(sizeof(CBulanciConfigStore::ControlProfile) == 6);
C_ASSERT(sizeof(CBulanciConfigStore::Binding) == 6);
C_ASSERT(sizeof(CBulanciConfigStore) == 0x89);
