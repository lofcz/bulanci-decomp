#ifndef BULANCI_CONFIG_STORE_H
#define BULANCI_CONFIG_STORE_H

#include "CDsString.h"
#include "CDynPtrArray.h"
#include "CDSChain.h"
#include "IDSStream.h"
#include "IDSStorage.h"

#pragma pack(push, 1)
struct CBulanciConfigStore {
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
    struct ControlProfile { uchar keys[6]; };
    // !DECL 0x0040a0b0 BEGIN
    /* 40A0B0 */ void BuildLevelResourceTable();
    // !DECL 0x0040a0b0 END
    // !DECL 0x00408ff0 BEGIN
    /* 408FF0 */ static int __cdecl CompareLevels(const void* first, const void* second);
    // !DECL 0x00408ff0 END
    // !DECL 0x004090c0 BEGIN
    /* 4090C0 */ void ClearProfiles();
    // !DECL 0x004090c0 END
    // !DECL 0x00409cd0 BEGIN
    /* 409CD0 */ void SaveConfigToRegistry();
    // !DECL 0x00409cd0 END
    // !DECL 0x00409f20 BEGIN
    /* 409F20 */ void ClearLevels();
    // !DECL 0x00409f20 END
    // !DECL 0x00409f60 BEGIN
    /* 409F60 */ void EnumerateLevelScripts(IDSStorage* storage);
    // !DECL 0x00409f60 END
    // !DECL 0x0040a290 BEGIN
    /* 40A290 */ void InstallFactoryDefaults();
    // !DECL 0x0040a290 END
    // !DECL 0x0040a380 BEGIN
    /* 40A380 */ ~CBulanciConfigStore();
    // !DECL 0x0040a380 END
    // !DECL 0x0040a440 BEGIN
    /* 40A440 */ void LoadConfigFromRegistry();
    // !DECL 0x0040a440 END
    struct Binding {
        // !DECL 0x004097d0 BEGIN
        // Generated default constructor.
        // !DECL 0x004097d0 END
        // !DECL 0x004097e0 BEGIN
        // Generated destructor.
        // !DECL 0x004097e0 END
        uchar primary;
        uchar secondary;
        CDsString label;
    };

    uint localPlayerId;
    uchar signature;
    uchar firstLocalPlayer;
    uchar localPlayerCount;
    uchar reserved[6];
    Binding bindings[6];
    uchar options[4];
    CDynPtrArray levels;
    CDsString configTail;
    int panBinding;
    int reservedAudio;
    int historyPage;
    uchar committed;
    struct OptionBlock { uchar flags[2]; int limits[3]; } optionBlock;
    CDSChain chain;
    uchar hydrated;
    CDynPtrArray profiles;
    int ProfileCount() const { return profiles.size; }
    ControlProfile* ProfileAt(uint index) const { return static_cast<ControlProfile*>(profiles.entries[index]); }
};
#pragma pack(pop)

STATIC_ASSERT(sizeof(CBulanciConfigStore::Binding) == 6);
STATIC_ASSERT(sizeof(CBulanciConfigStore) == 0x89);

#endif
