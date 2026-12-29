#ifndef BULANCI_CONFIG_STORE_H
#define BULANCI_CONFIG_STORE_H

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

        // !DECL 0x004097f0 BEGIN
        ~Level();
        // !DECL 0x004097f0 END
    };

    // !DECL 0x0040a680 BEGIN
    CBulanciConfigStore();
    // !DECL 0x0040a680 END
    struct ControlProfile { uchar keys[ActionCount]; };
    // !DECL 0x0040a0b0 BEGIN
    void BuildLevelResourceTable();
    // !DECL 0x0040a0b0 END
    // !DECL 0x00408ff0 BEGIN
    static int __cdecl CompareLevels(const void* first, const void* second);
    // !DECL 0x00408ff0 END
    // !DECL 0x004090c0 BEGIN
    void ClearProfiles();
    // !DECL 0x004090c0 END
    // !DECL 0x00409cd0 BEGIN
    void SaveConfigToRegistry();
    // !DECL 0x00409cd0 END
    // !DECL 0x00409f20 BEGIN
    void ClearLevels();
    // !DECL 0x00409f20 END
    // !DECL 0x00409f60 BEGIN
    void EnumerateLevelScripts(IDSStorage* storage);
    // !DECL 0x00409f60 END
    // !DECL 0x0040a290 BEGIN
    void InstallFactoryDefaults();
    // !DECL 0x0040a290 END
    // !DECL 0x0040a380 BEGIN
    ~CBulanciConfigStore();
    // !DECL 0x0040a380 END
    // !DECL 0x0040a440 BEGIN
    void LoadConfigFromRegistry();
    // !DECL 0x0040a440 END
    struct Binding {
        // !DECL 0x004097d0 BEGIN
        // !DECL 0x004097d0 END
        // !DECL 0x004097e0 BEGIN
        // !DECL 0x004097e0 END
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

#endif
