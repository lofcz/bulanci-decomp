#include "CBulanciConfigStore.h"
#include "CBulanci.h"
#include "CDSFileFind.h"
#include "CDSRegKey.h"
#include "CDirectKeyb.h"
#include "CDSEasyMemStream.h"
#include "CDSGZipStream.h"
#include "CDSSimpleException.h"
#include "CDSApiException.h"
#include "CDSScript.h"
#include "CDSStrmResInfo.h"
#include "CLevelScript.h"
#include "CSetupDlg.h"
#include "GameText.h"
#include <stdlib.h>

const wchar_t* CBulanciConfigStore::configValueName = L"Config";
CBulanciConfigStore::ControlProfile CBulanciConfigStore::defaultProfiles[] = {
    {{ DIK_LEFT, DIK_RIGHT, DIK_UP, DIK_DOWN, DIK_SPACE, DIK_C }},
    {{ DIK_S, DIK_F, DIK_E, DIK_D, DIK_A, DIK_Q }},
    {{ DIK_J, DIK_L, DIK_I, DIK_K, DIK_M, DIK_N }},
    {{ DIK_NUMPAD4, DIK_NUMPAD6, DIK_NUMPAD8, DIK_NUMPAD5, DIK_NUMPAD0, DIK_NUMPAD1 }}
};
uchar CBulanciConfigStore::defaultPlayerColors[BindingCount] = { 0, 0, 2, 0, 2, 4 };
uchar CBulanciConfigStore::defaultProfileIndices[BindingCount] = { 0, 1, 3, 1, 2, 3 };
const wchar_t* CBulanciConfigStore::defaultPlayerNames[BindingCount] = {
    L"Bulík", L"Bulík", L"Uzlík", L"Bulík", L"Uzlík", L"Mazlík"
};
const wchar_t* CBulanciConfigStore::emptyText = L"";
const wchar_t CBulanciConfigStore::defaultLevelGuid[] = L"0DDB62C1-2E2E-430c-A914-73AD2669796A";

CBulanciConfigStore::CBulanciConfigStore() {
    loaded = false;
    LoadConfigFromRegistry();
}

CBulanciConfigStore::~CBulanciConfigStore() {
    SaveConfigToRegistry();
    ClearProfiles();
    ClearLevels();
}

void CBulanciConfigStore::InstallFactoryDefaults() {
    ClearProfiles();
    version = CurrentVersion;
    const int profileCount = _countof(defaultProfiles);
    for (int i = 0; i < profileCount; ++i) {
        ControlProfile* profile = new ControlProfile;
        for (int key = 0; key < ActionCount; ++key)
            profile->keys[key] = defaultProfiles[i].keys[key];
        profiles.Insert(profile, NULL, true);
    }
    for (int i = 0; i < BindingCount; ++i) {
        bindings[i].color = defaultPlayerColors[i];
        bindings[i].profile = defaultProfileIndices[i];
        bindings[i].name.Assign(defaultPlayerNames[i]);
    }
    lobby.playerCountIndex = MaxLocalPlayers - 1;
    lobby.localCountIndex = MaxLocalPlayers - 1;
    lobby.provider = TcpIp;
    lobby.sessionMode = CreateGame;
    round.gameType = TimeLimit;
    round.weaponMode = AllWeapons;
    round.scoreLimits[ScoreLimit] = 30;
    round.scoreLimits[TimeLimit] = 180;
    round.scoreLimits[DeathLimit] = 30;
    levelGuid.Assign(defaultLevelGuid);
    audioBalance = 0;
    legacyAudioSetting = 0;
    historyPage = 0;
    supportsWeaponMode = true;
}

void CBulanciConfigStore::LoadConfigFromRegistry() {
    try {
        CDSRegKey key(HKEY_LOCAL_MACHINE, CBulanci::RegistryKey(), KEY_ALL_ACCESS);
        CDSEasyMemStream memory(ConfigBufferSize, ConfigBufferGrowth);
        key.ReadBinary(configValueName, &memory);
        CDSGZipStream gzip(&memory, false);
        gzip.ReadBytes(&version, sizeof(version));
        if (version != CurrentVersion)
            CDSSimpleException::Throw(CDSException::InvalidFormat, GameText::InvalidFileFormat);

        uchar count;
        gzip.ReadBytes(&count, sizeof(count));
        while (count--) {
            ControlProfile* profile = new ControlProfile;
            gzip.ReadBytes(profile, sizeof(ControlProfile));
            profiles.Insert(profile, NULL, true);
        }

        for (uint i = 0; i < BindingCount; ++i) {
            gzip.ReadBytes(&bindings[i].color, sizeof(bindings[i].color));
            gzip.ReadBytes(&bindings[i].profile, sizeof(bindings[i].profile));
            bindings[i].name.ReadNarrow(&gzip);
        }

        gzip.ReadBytes(&lobby, sizeof(lobby));
        gzip.ReadBytes(&round, sizeof(round));
        gzip.ReadBytes(&audioBalance, sizeof(audioBalance));
        gzip.ReadBytes(&legacyAudioSetting, sizeof(legacyAudioSetting));
        gzip.ReadBytes(&historyPage, sizeof(historyPage));
        levelGuid.ReadNarrow(&gzip);
        loaded = true;
        levelScores.Deserialize(&gzip);
        version = CurrentVersion;
        supportsWeaponMode = true;
    } catch (CDSException* error) {
        error->ReleaseObject();
        InstallFactoryDefaults();
        loaded = true;
    }
    CSetupDlg::PreviewBalance(audioBalance);
}

void CBulanciConfigStore::SaveConfigToRegistry() {
    try {
        CDSEasyMemStream memory(ConfigBufferSize, ConfigBufferGrowth);
        CDSGZipStream gzip(&memory, true);
        gzip.WriteBytes(&version, sizeof(version));
        uchar count = static_cast<uchar>(ProfileCount());
        gzip.WriteBytes(&count, sizeof(count));
        for (uchar i = 0; i < count; ++i)
            gzip.WriteBytes(ProfileAt(i), sizeof(ControlProfile));
        for (uint i = 0; i < BindingCount; ++i) {
            gzip.WriteBytes(&bindings[i].color, sizeof(bindings[i].color));
            gzip.WriteBytes(&bindings[i].profile, sizeof(bindings[i].profile));
            CDsString(bindings[i].name).Write(&gzip);
        }
        gzip.WriteBytes(&lobby, sizeof(lobby));
        gzip.WriteBytes(&round, sizeof(round));
        gzip.WriteBytes(&audioBalance, sizeof(audioBalance));
        gzip.WriteBytes(&legacyAudioSetting, sizeof(legacyAudioSetting));
        gzip.WriteBytes(&historyPage, sizeof(historyPage));
        CDsString(levelGuid).WriteNarrow(&gzip);
        levelScores.Serialize(&gzip);
        gzip.FinishStream();
        gzip.flags = IDSStream::Closed;

        CDSRegKey key(HKEY_LOCAL_MACHINE, CBulanci::RegistryKey(), KEY_ALL_ACCESS);
        key.WriteBinary(configValueName, &memory);
    } catch (CDSException* error) {
        error->ReleaseObject();
    }
}

void CBulanciConfigStore::ClearProfiles() {
    uchar count = static_cast<uchar>(ProfileCount());
    while (count)
        delete ProfileAt(--count);
    profiles.Clear();
}

CBulanciConfigStore::Level::~Level() {}

void CBulanciConfigStore::ClearLevels() {
    int count = levels.size;
    while (count)
        delete LevelAt(--count);
    levels.Clear();
}

int __cdecl CBulanciConfigStore::CompareLevels(const void* first, const void* second) {
    const Level* left = *static_cast<Level* const*>(first);
    const Level* right = *static_cast<Level* const*>(second);
    return left->sortOrder - right->sortOrder;
}

void CBulanciConfigStore::EnumerateLevelScripts(IDSStorage* storage) {
    for (int count = storage->GetCount(); count;) {
        CDSStrmResInfo* info = storage->GetEntry(--count);
        if (info->GetClassId() == CLevelScript::ClassId) {
            uint key = info->GetResourceId();
            CDSReference<CDSScript> script(storage->GetResourceAs<CDSScript>(key));
            int language = CzechLanguage;
            script->CallExport(LevelEvent::Describe, 1, &language);
            Level* level = new Level;
            level->key = info->GetResourceId();
            level->title.Assign(reinterpret_cast<const wchar_t*>(script->GetGlobalVar(LevelTitle)));
            level->sortOrder = script->GetGlobalVar(LevelSortOrder);
            level->guid.Assign(reinterpret_cast<const wchar_t*>(script->GetGlobalVar(LevelGuid)));
            level->storage.Reset(storage);
            storage->AddRef();
            levels.Insert(level, NULL, true);
        }
    }
}

void CBulanciConfigStore::BuildLevelResourceTable() {
    ClearLevels();
    EnumerateLevelScripts(dsApp->resources);
    wchar_t filename[CBulanci::ModulePathCapacity];
    filename[0] = 0;
    if (!GetModuleFileNameW(NULL, filename, CBulanci::ModulePathCapacity))
        CDSApiException::ThrowLastError();
    wchar_t* separator = wcsrchr(filename, L'\\');
    if (!separator)
        CDSApiException::ThrowFromWin32(ERROR_BAD_ENVIRONMENT);
    *separator = 0;
    CDsString pattern;
    pattern.Format(L"%s\\*.eap", filename);
    CDSFileFind files(pattern);
    while (files.Found()) {
        CDSReference<IDSStorage> pack(CBulanci::GetApp()->OpenPackStream(
            files.GetPath(), CBulanci::ExternalPack, CBulanci::SkipInvalidPack));
        if (pack)
            EnumerateLevelScripts(pack);
        files.Next();
    }
    if (levels.size > 1)
        qsort(levels.entries, levels.size, sizeof(void*), CompareLevels);
}
