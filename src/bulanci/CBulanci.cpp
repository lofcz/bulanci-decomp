#include "CBulanci.h"
#include "_Globals.h"
#include "CDirectKeyb.h"
#include "CDSEasyMemStream.h"
#include "CDSGZipStream.h"
#include "CDSSimpleException.h"
#include "GameText.h"
#include "CDSException.h"
#include "IDSStream.h"
#include "CDSFlxFile.h"
#include "IDSAudioSource.h"
#include <string.h>
#include "CDSScript.h"
#include "CDSDsmFile.h"
#include "CLevelScript.h"
#include "CDSApiException.h"
#include "CMsgDialog.h"
#include "CScore.h"
#include "CSetupDlg.h"
#include "CPoem.h"
#include "CDSMpxStream.h"
#include "CDSBmpImage.h"
#include "CDSRasterBlit.h"
#include "CHistoryScript.h"
#include "CHelpScript.h"
#include "CDSAudioPlayer.h"
#include "CDSStrmResInfo.h"
#include "CDSHeapBuffer.h"
#include "CDSResourceSign.h"
#include "CDSFileStream.h"
#include "CDSStreamStorage.h"
#include "CAdvertising.h"
#include "CMenu.h"
#include "CGunMouse.h"
#include "CDate.h"
extern ClassRegEntry jpegImageClass;

extern "C" void __cdecl srand(uint seed);
extern "C" void __cdecl qsort(void*, size_t, size_t, int (__cdecl *)(const void*, const void*));

extern "C" __declspec(dllimport) DWORD __stdcall GetModuleFileNameW(HMODULE, wchar_t*, DWORD);

const wchar_t* bulanciRegistryPath = L"Software\\SleepTeam\\Bulanci";
const wchar_t* emptyFilePath = L"";
uint startupResources[] = {
    0x10139, 0x1013c, 0x1013d, 0x1013e, 0x10013, 0x1001c, 0x1001d, 0x1001e, 0x1001f, 0x10020,
    0x10021, 0x10043, 0x10044, 0x1004b, 0x1004c, 0x10093, 0x10094, 0x1006c, 0x1006d, 0x1006e,
    0x1006f, 0x10070, 0x10075, 0x10076, 0x10077, 0x10078, 0x10079, 0x1007a, 0x1007b, 0x1007c,
    0x10080, 0x10081, 0x10082, 0x10083, 0x10084, 0x10085, 0x10086, 0x10087, 0x10088, 0x10089,
    0x1008a, 0x1008b, 0x1008c, 0x1008d, 0x1008e, 0x1008f, 0x10090, 0x10091, 0x10092, 0x10095,
    0x100a6, 0x100a9, 0x100ac, 0x100ad, 0x100ae, 0x100af, 0x100b3, 0x100c4, 0x100c6, 0x100c8,
    0x100ca, 0x100d4, 0x100d5, 0x10109, 0x1010a, 0x1010b, 0x1010d, 0x1010e, 0x1010f, 0x10110,
    0x10111, 0x10112, 0x10113, 0x10114, 0x10127, 0x10128, 0x10129, 0x1012a, 0x1012b, 0x1012c,
    0x1012d, 0x1012e, 0x100b4, 0x100b5, 0x100b6, 0x100b7, 0x100b8, 0x100b9, 0x100ba, 0x100bb,
    0x100bc, 0x100bd, 0x100be, 0x100bf, 0x100c0, 0x100c1, 0x100c2, 0x100c3, 0x10096, 0x100a4,
    0x10097, 0x10098, 0x10099, 0x1009a, 0x1009b, 0x1009c, 0x1009d, 0x1009e, 0x1009f, 0x1012f
};

const wchar_t* configValueName = L"Config";
uchar defaultProfiles[CBulanciConfigStore::DefaultProfileCount][CBulanciConfigStore::ActionCount] = {
    {DIK_LEFT, DIK_RIGHT, DIK_UP, DIK_DOWN, DIK_SPACE, DIK_C},
    {DIK_S, DIK_F, DIK_E, DIK_D, DIK_A, DIK_Q},
    {DIK_J, DIK_L, DIK_I, DIK_K, DIK_M, DIK_N},
    {DIK_NUMPAD4, DIK_NUMPAD6, DIK_NUMPAD8, DIK_NUMPAD5, DIK_NUMPAD0, DIK_NUMPAD1}
};
uchar defaultPrimary[CBulanciConfigStore::BindingCount] = {0, 0, 2, 0, 2, 4};
uchar defaultSecondary[CBulanciConfigStore::BindingCount] = {0, 1, 3, 1, 2, 3};
const wchar_t* defaultLabels[CBulanciConfigStore::BindingCount] = {
    L"Bul\u00edk", L"Bul\u00edk", L"Uzl\u00edk", L"Bul\u00edk", L"Uzl\u00edk", L"Mazl\u00edk"
};
const wchar_t* configEmptyString = L"";
extern const wchar_t defaultLevel[] = L"0DDB62C1-2E2E-430c-A914-73AD2669796A";

extern "C" __declspec(dllimport) wchar_t* __stdcall GetCommandLineW();

extern "C" __declspec(dllimport) BOOL __stdcall DeleteFileW(const wchar_t* path);

inline const wchar_t* FilePathOrEmpty(const CDsString& path) {
    return path.Buffer() ? path.Buffer() : emptyFilePath;
}

static inline void RestoreBalance(int value) {
    CDSAudioPlayer::SetPanPreview(value);
}

static inline void CenterWindow(CDSView& dialog, CDSView* parent) {
    const CDSRect& area = parent->GetBounds();
    dialog.SetPosition((area.right - area.left - dialog.Width()) / 2,
                       (area.bottom - area.top - dialog.Height()) / 2);
    const int top = area.top;
    dialog.OffsetRectAndAdapt(area.left, top);
}

ClassRegEntry bulanciClass(CBulanci::ClassId, &dsAppClass, CBulanci::CreateObject);

extern "C" int __stdcall WinMain(HINSTANCE instance, HINSTANCE, char* commandLine, int) {
    return CDSApp::AppMain(instance, CDsShortWideConversion(commandLine).text, &bulanciClass);
}

CDSFileFind::CDSFileFind(CDsString pattern)
    : handle(INVALID_HANDLE_VALUE) {
    FindFirst(pattern);
}

CDsString CDSFileFind::GetPath() const {
    CDsString path;
    const wchar_t* base = directory.Data();
    if (!base)
        base = emptyFilePath;
    path.SetPath(base, data.cFileName);
    return path;
}

void CBulanci::SetCommandLine(const wchar_t*) {
    commandLine.Assign(GetCommandLineW());
    int quote = commandLine.FindLast(L'"', -1);
    if (quote > 0)
        commandLine = commandLine.Substring(quote + 2, -1);
}

void CBulanci::OpenNetworkSession() {
    try {
        menu->CMenu_SetButtonsBright(false);
        game.OpenNetworkSession();
        PostEventIfPresent(menu, CDSEventRecord::Command, GameEvent::SessionReady, 0, 0);
    } catch (CDSException* error) {
        if (HandleException(error) != CDSException::Quit)
            PostEventIfPresent(menu, CDSEventRecord::Command, GameEvent::ShowStartGame, 0, 0);
    }
    menu->CMenu_SetButtonsBright(true);
}

bool CBulanci::StartGameAndShowPostMatchScore() {
    bool quit = false;
    try {
        game.CGame_StartGame();
    } catch (CDSException* error) {
        quit = HandleException(error) == CDSException::Quit;
    }
    if (!quit) {
        CScore score(&game);
        if (score.CDSView_DoModal(this) == CDSEventRecord::Quit)
            PostEventIfPresent(modalView, CDSEventRecord::Command, CDSEventRecord::Quit, 0, 0);
        const uchar* lobby = game.LobbySettings();
        if (!lobby[CBulanciConfigStore::JoinGame] &&
            lobby[CBulanciConfigStore::PlayerCountIndex] == lobby[CBulanciConfigStore::LocalCountIndex])
            reopenLocalSession = true;
    }
    return !quit;
}

IDSStorage* CBulanci::OpenPackStream(CDsString path, int embedded, int throwOnError) {
    CDsString extension = path.GetPathExtension().Lower();
    if (extension.Compare(L"eap") && extension.Compare(L"exe"))
        return 0;
    CDSStreamRef file(new CDSFileStream(path, IDSStream::Read | IDSStream::Share));
    if (embedded) {
        const int words = 1000000;
        const int wordSize = sizeof(uint);
        const int pageSize = 4096;
        CDSHeapBuffer buffer(words * wordSize);
        file->Seek(0, IDSStream::SeekFromStart);
        file->ReadBytes(buffer.get(), words * wordSize);
        const uint* data = reinterpret_cast<const uint*>(buffer.get());
        for (int i = 0; i < words; i += pageSize / wordSize) {
            if (data[i] == CDSGZipStream::Signature) {
                file->Seek(i * wordSize, IDSStream::SeekFromStart);
                break;
            }
        }
    }
    try {
        CDSStreamRef gzip;
        CDSStreamReference<IDSStorage> storage;
        try {
            gzip = new CDSGZipStream(file, false);
            storage = new CDSStreamStorage(gzip);
        } catch (CDSException* error) {
            if (throwOnError)
                throw error;
            error->ReleaseObject();
        }
        if (!storage)
            return 0;
        if (embedded)
            return storage.Detach();
        int remaining = storage->GetCount();
        while (remaining--) {
            CDSStrmResInfo* entry = storage->GetEntry(remaining);
            uint classId = entry->GetType();
            if (classId != CDSResourceSign::ClassId)
                continue;
            uint key = entry->resourceKey;
            CDSResourceSign* sign = static_cast<CDSResourceSign*>(storage->GetResource(key, 0));
            CDate minimum;
            minimum.SetDate(2006, 1, 16);
            if (sign->GetDate().Packed() >= minimum.Packed()) {
                sign->ReleaseObject();
                return storage.Detach();
            }
            sign->ReleaseObject();
            break;
        }
    } catch (CDSException* error) {
        if (throwOnError)
            throw error;
        error->ReleaseObject();
    }
    return 0;
}

void CBulanci::CDSApp_PreCreateHook() {
    CBulanciConfigStore& settings = game.Settings();
    wchar_t path[4096];
    if (!GetModuleFileNameW(0, path, 4096))
        CDSApiException::CDSApiException_ThrowFromGetLastError();
    IDSStorage* pack = OpenPackStream(path, true, true);
    resources.Reset(pack);
    AssignResourceIndexSlot(GunCursor, new CGunMouse);
    settings.BuildLevelResourceTable();
}

void CBulanci::ShowSetupDialog(CDSView* parent) {
    CBulanciConfigStore& settings = game.Settings();
    CSetupDlg dialog;
    dialog.SetVolumeBinding(settings.audioBalance);
    CenterWindow(dialog, parent);
    ushort result = dialog.CDSView_DoModal(this);
    switch (result) {
    case CDSEventRecord::Accept:
        settings.audioBalance = dialog.GetVolumeBinding();
        break;
    case CDSEventRecord::Quit:
    case GameEvent::RoundComplete:
    case GameEvent::AbortRound:
        parent->PostEvent(CDSEventRecord::Command, result, 0, 0);
        break;
    default:
        RestoreBalance(settings.audioBalance);
    }
}

void CBulanci::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::ShowMenu) {
        cursor = GunCursor;
        menu = new CMenu(first, reopenLocalSession, second != 0);
        reopenLocalSession = false;
        ushort result = menu->CDSView_DoModal(this);
        delete menu;
        menu = 0;
        cursor = HiddenCursor;
        switch (result) {
        case CDSEventRecord::Quit:
        case GameEvent::Exit:
            EndModal(CDSEventRecord::Quit);
            break;
        case GameEvent::Play:
            PostEventIfPresent(this, CDSEventRecord::Command, GameEvent::StartGame, 0, 0);
            break;
        }
    } else if (message == GameEvent::StartGame) {
        if (StartGameAndShowPostMatchScore())
            PostEventIfPresent(this, CDSEventRecord::Command, GameEvent::ShowMenu, 0, 0);
    } else if (message == GameEvent::ShowSplash) {
        {
            CAdvertising splash;
            splash.LoadSplashImage(SplashImage, 4000);
            splash.CDSView_DoModal(this);
        }
        PostEvent(CDSEventRecord::Command, GameEvent::ShowMenu, 0, 1);
    } else {
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
    }
}

CBulanci::CBulanci()
    : CDSApp(L"Bulanci", bulanciRegistryPath) {
    EnableOptions(CustomCursor);
    menu = 0;
    cursor = HiddenCursor;
    bounds = CDSRect(0, 0, ScreenWidth, ScreenHeight);
    reopenLocalSession = false;
    ClassRegEntry::InitializeClassIdLookup(&jpegImageClass);
    ClassRegEntry::InitializeClassIdLookup(&flxFileClass);
    ClassRegEntry::InitializeClassIdLookup(&bmpImageClass);
    ClassRegEntry::InitializeClassIdLookup(&mpxStreamClass);
    ClassRegEntry::InitializeClassIdLookup(&audioBankClass);
    ClassRegEntry::InitializeClassIdLookup(&dsmClass);
    ClassRegEntry::InitializeClassIdLookup(&levelScriptClass);
    ClassRegEntry::InitializeClassIdLookup(&poemClass);
    ClassRegEntry::InitializeClassIdLookup(&historyScriptClass);
    ClassRegEntry::InitializeClassIdLookup(&helpScriptClass);
}

ClassRegEntry* CBulanci::GetObjectClassTable() {
    return &bulanciClass;
}

uint CBulanci::GetCursor(const int*) {
    return cursor;
}

CBulanci::~CBulanci() {
}

CDSPtrSlotVec* CBulanci::BuildResourceBank(const uint* keys, int count, IDSStorage* storage) {
    if (!storage)
        storage = resources;
    CDSPtrSlotVec* bank = new CDSPtrSlotVec(count);
    memset(bank->entries, 0, count * sizeof(void*));
    resourceBanks.Insert(bank, 0, true);
    while (count) {
        CDSObject* resource = storage->GetResource(keys[--count], 0);
        IDSAudioSource* audio = resource->TryCast<IDSAudioSource>();
        if (audio)
            audio->GetSourceInfo();
        IDSVideoSource* video = resource->TryCast<IDSVideoSource>();
        if (video)
            video->CloseStream();
        bank->entries[count] = resource;
    }
    return bank;
}

void* __cdecl CBulanci::CreateObject() {
    return new CBulanci;
}

void CBulanci::OnCreate() {
    srand(CDateTime::LocalTime().time.ToMilliseconds());
    CDSApp::OnCreate();
    BuildResourceBank(startupResources, sizeof(startupResources) / sizeof(startupResources[0]), 0);
    defaultSoundBank.Reset(static_cast<CDSAudioBank*>(resources->GetResource(DefaultSoundBank, 0)));
    ResizeClientAndDisplayMode(ScreenWidth, ScreenHeight, CDSRasterBlit::BGRA32, true, true);
    PostEventIfPresent(this, CDSEventRecord::Command, GameEvent::ShowSplash, 0, 0);
}

void CBulanci::ReleaseResourceBank(CDSPtrSlotVec* bank) {
    for (uint remaining = bank->count; remaining; ) {
        CDSObject* resource = static_cast<CDSObject*>(bank->entries[--remaining]);
        if (resource)
            resource->ReleaseObject();
    }
    int index = resourceBanks.IndexOf(bank);
    if (index >= 0)
        resourceBanks.RemoveRange(index, 1);
    delete bank;
}

void CBulanci::ReleaseObject() {
    defaultSoundBank.Clear();
    CDsString pattern;
    pattern.Format(L"%s*.tmp", CDsString::TempDirectory().Buffer());
    CDSFileFind files(pattern);
    while (files.Found()) {
        DeleteFileW(FilePathOrEmpty(files.GetPath()));
        files.Next();
    }
    for (int count = resourceBanks.size; count; )
        ReleaseResourceBank(static_cast<CDSPtrSlotVec*>(resourceBanks[--count]));
    CDSApp::ReleaseObject();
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
        gzip.WriteBytes(lobby, sizeof(lobby));
        gzip.WriteBytes(&round, sizeof(round));
        gzip.WriteBytes(&audioBalance, sizeof(audioBalance));
        gzip.WriteBytes(&legacyAudioSetting, sizeof(legacyAudioSetting));
        gzip.WriteBytes(&historyPage, sizeof(historyPage));
        CDsString(levelName).WriteNarrow(&gzip);
        levelScores.Serialize(&gzip);
        gzip.CloseInt();
        gzip.flags = IDSStream::Closed;

        BulanciRegistry::Key key(HKEY_LOCAL_MACHINE, bulanciRegistryPath, KEY_ALL_ACCESS);
        key.WriteBinary(configValueName, &memory);
    } catch (CDSException* error) {
        error->ReleaseObject();
    }
}

void CBulanciConfigStore::EnumerateLevelScripts(IDSStorage* storage) {
    for (int count = storage->GetCount(); count; ) {
        CDSStrmResInfo* info = storage->GetEntry(--count);
        if (info->classId == CLevelScript::ClassId) {
            uint key = info->resourceKey;
            CDSStreamReference<CDSScript> script(static_cast<CDSScript*>(storage->GetResource(key, 0)));
            int descriptionRequest = 1;
            script->CallExport(LevelEvent::Describe, 1, &descriptionRequest);
            Level* level = new Level;
            level->key = info->resourceKey;
            level->title.Assign(reinterpret_cast<const wchar_t*>(script->GetGlobalVar(Level::Title)));
            level->sortOrder = script->GetGlobalVar(Level::SortOrder);
            level->name.Assign(reinterpret_cast<const wchar_t*>(script->GetGlobalVar(Level::Name)));
            level->storage.Reset(storage);
            storage->AddRef();
            levels.Insert(level, NULL, true);
        }
    }
}

void CBulanciConfigStore::BuildLevelResourceTable() {
    ClearLevels();
    EnumerateLevelScripts(dsApp->resources);
    wchar_t filename[4096];
    filename[0] = 0;
    if (!GetModuleFileNameW(0, filename, 4096))
        CDSApiException::CDSApiException_ThrowFromGetLastError();
    wchar_t* separator = wcsrchr(filename, L'\\');
    if (!separator)
        CDSApiException::CDSApiException_ThrowFromWin32(ERROR_BAD_ENVIRONMENT);
    *separator = 0;
    CDsString pattern;
    pattern.Format(L"%s\\*.eap", filename);
    CDSFileFind files(pattern);
    while (files.Found()) {
        CDSStreamReference<IDSStorage> pack(CBulanci::GetApp()->OpenPackStream(files.GetPath(), false, false));
        if (pack)
            EnumerateLevelScripts(pack);
        files.Next();
    }
    if (levels.size > 1)
        qsort(levels.entries, levels.size, sizeof(void*), CompareLevels);
}

void CBulanciConfigStore::InstallFactoryDefaults() {
    ClearProfiles();
    version = CurrentVersion;
    for (int i = 0; i < DefaultProfileCount; ++i) {
        ControlProfile* profile = new ControlProfile;
        for (int key = 0; key < ActionCount; ++key)
            profile->keys[key] = defaultProfiles[i][key];
        profiles.Insert(profile, NULL, true);
    }
    for (int i = 0; i < BindingCount; ++i) {
        bindings[i].color = defaultPrimary[i];
        bindings[i].profile = defaultSecondary[i];
        bindings[i].name.Assign(defaultLabels[i]);
    }
    lobby[PlayerCountIndex] = 2;
    lobby[LocalCountIndex] = 2;
    lobby[Provider] = TcpIp;
    lobby[JoinGame] = 0;
    round.gameType = TimeLimit;
    round.weaponMode = AllWeapons;
    round.scoreLimits[ScoreLimit] = 30;
    round.scoreLimits[TimeLimit] = 180;
    round.scoreLimits[DeathLimit] = 30;
    levelName.Assign(defaultLevel);
    audioBalance = 0;
    legacyAudioSetting = 0;
    historyPage = 0;
    supportsWeaponMode = true;
}

CDSAudioPlayer* CBulanci::CreateAudioPlayerFromResource(uint channel, uint key, uint pan,
                                                       IDSEventHandler* receiver, bool preload) {
    CDSObject* resource = CBulanci::GetApp()->game.GetResource(key);
    CDSStreamReference<IDSAudioSource> audio(resource, audioSourceInterface);
    audio->GetSourceInfo();
    return CDSAudioPlayer::Create(channel, audio, pan, receiver, preload);
}

void CBulanciConfigStore::LoadConfigFromRegistry() {
    try {
        BulanciRegistry::Key key(HKEY_LOCAL_MACHINE, bulanciRegistryPath, KEY_ALL_ACCESS);
        CDSEasyMemStream memory(ConfigBufferSize, ConfigBufferGrowth);
        key.ReadBinary(configValueName, &memory);
        CDSGZipStream gzip(&memory, false);
        gzip.ReadBytes(&version, sizeof(version));
        if (version != CurrentVersion)
            CDSSimpleException::CDSSimpleException_Throw(CDSException::InvalidFormat, GameText::InvalidFileFormat);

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

        gzip.ReadBytes(lobby, sizeof(lobby));
        gzip.ReadBytes(&round, sizeof(round));
        gzip.ReadBytes(&audioBalance, sizeof(audioBalance));
        gzip.ReadBytes(&legacyAudioSetting, sizeof(legacyAudioSetting));
        gzip.ReadBytes(&historyPage, sizeof(historyPage));
        levelName.ReadNarrow(&gzip);
        loaded = true;
        levelScores.Deserialize(&gzip);
        version = CurrentVersion;
        supportsWeaponMode = true;
    } catch (CDSException* error) {
        error->ReleaseObject();
        InstallFactoryDefaults();
        loaded = true;
    }
    RestoreBalance(audioBalance);
}

CDSFileFind::~CDSFileFind() {
    Close();
}

BulanciRegistry::Key::Key(HKEY root, CDsString subkey, REGSAM access) : handle(0) {
    Create(root, subkey, access);
}

CBulanciConfigStore::~CBulanciConfigStore() {
    SaveConfigToRegistry();
    ClearProfiles();
    ClearLevels();
}

void CBulanciConfigStore::ClearLevels() {
    int count = levels.size;
    while (count)
        delete LevelAt(--count);
    levels.Clear();
}

void CBulanciConfigStore::ClearProfiles() {
    uchar count = static_cast<uchar>(ProfileCount());
    while (count)
        delete ProfileAt(--count);
    profiles.Clear();
}

int __cdecl CBulanciConfigStore::CompareLevels(const void* first, const void* second) {
    const Level* left = *static_cast<Level* const*>(first);
    const Level* right = *static_cast<Level* const*>(second);
    return left->sortOrder - right->sortOrder;
}

CBulanciConfigStore::Level::~Level() {
}

uint CBulanci::HandleException(CDSException* error) {
    uint code = error->GetErrorCode();
    if (code != CDSException::Cancelled && code != CDSException::Quit) {
        if (CMsgDialog::ShowModal(error->CDSException_GetMessageW()) == CDSEventRecord::Quit)
            code = CDSException::Quit;
    }
    error->ReleaseObject();
    if (code == CDSException::Quit)
        PostEventIfPresent(modalView, CDSEventRecord::Command, CDSEventRecord::Quit, 0, 0);
    return code;
}

CGame* __stdcall CBulanci::GetCurrentGame() {
    return CBulanci::GetApp()->GetGame();
}

CBulanciConfigStore::CBulanciConfigStore() {
    loaded = false;
    LoadConfigFromRegistry();
}

void CBulanci::CDSView_DispatchEvent(CDSEventRecord* event) {
    CDSApp::CDSView_DispatchEvent(event);
}

void CBulanci::Render() {
    CDSApp::Render();
}

uchar* CBulanci::GetLobbySettings() {
    return game.LobbySettings();
}
