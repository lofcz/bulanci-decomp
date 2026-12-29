#include "CBulanci.h"
#include "CDSJpegImage.h"
#include "GameResource.h"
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

extern "C" void __cdecl srand(uint seed);
extern "C" void __cdecl qsort(void*, size_t, size_t, int (__cdecl *)(const void*, const void*));

enum { ModulePathCapacity = 4096, SplashDurationMs = 4000 };

const wchar_t* bulanciRegistryPath = L"Software\\SleepTeam\\Bulanci";
const wchar_t* emptyFilePath = L"";
uint startupResources[] = {
    GameResource::NightOverlay, GameResource::StartBackground,
    GameResource::ExitBackground, GameResource::HistoryBackground,
    GameResource::PaletteImage, GameResource::FramedPortrait, GameResource::PortraitImage,
    GameResource::ButtonHover, GameResource::ButtonNormal, GameResource::ButtonPressed,
    GameResource::DigitFrame,
    GameResource::HistoryImage, GameResource::HistorySelectedImage,
    GameResource::ExitImage, GameResource::ExitSelectedImage,
    GameResource::StartImage, GameResource::StartSelectedImage,
    GameResource::PistolRound,
    GameResource::BulletDown, GameResource::BulletLeft, GameResource::BulletRight, GameResource::BulletUp,
    GameResource::PanelImage, GameResource::DigitStrip,
    GameResource::RadioUncheckedHover, GameResource::RadioCheckedHover,
    GameResource::RadioUnchecked, GameResource::RadioChecked, GameResource::RadioPressed,
    GameResource::ReloadBarImage, GameResource::PortraitFrame,
    GameResource::HorizontalThumbHover, GameResource::VerticalThumbHover,
    GameResource::HorizontalThumb, GameResource::VerticalThumb,
    GameResource::HorizontalThumbPressed, GameResource::VerticalThumbPressed,
    GameResource::DownHover, GameResource::LeftHover, GameResource::RightHover, GameResource::UpHover,
    GameResource::DownArrow, GameResource::LeftArrow, GameResource::RightArrow, GameResource::UpArrow,
    GameResource::DownPressed, GameResource::LeftPressed, GameResource::RightPressed, GameResource::UpPressed,
    GameResource::HighScoreBoard, GameResource::AmmoBackgroundImage, GameResource::ShotgunIcon, GameResource::PistolIcon,
    GameResource::CrosshairImage, GameResource::ButtonFont, GameResource::DefaultFont,
    GameResource::ShotgunPickup,
    GameResource::PlayerDown, GameResource::PlayerLeft, GameResource::PlayerRight, GameResource::PlayerUp,
    GameResource::SwitchHover, GameResource::SwitchIdle,
    GameResource::CursorDotC, GameResource::CursorDotB, GameResource::CursorDotA,
    GameResource::PistolDown, GameResource::PistolLeft, GameResource::PistolRight, GameResource::PistolUp,
    GameResource::ShotgunDown, GameResource::ShotgunLeft, GameResource::ShotgunRight, GameResource::ShotgunUp,
    GameResource::DeathDownDown, GameResource::DeathDownUp, GameResource::DeathLeftLeft, GameResource::DeathLeftRight,
    GameResource::DeathRightLeft, GameResource::DeathRightRight, GameResource::DeathUpDown, GameResource::DeathUpUp,
    GameResource::FirstPlaceA, GameResource::FirstPlaceB, GameResource::FirstPlaceC, GameResource::FirstPlaceD,
    GameResource::SecondPlaceA, GameResource::SecondPlaceB, GameResource::SecondPlaceC, GameResource::SecondPlaceD,
    GameResource::ThirdPlaceA, GameResource::ThirdPlaceB, GameResource::ThirdPlaceC, GameResource::ThirdPlaceD,
    GameResource::FourthPlaceA, GameResource::FourthPlaceB, GameResource::FourthPlaceC, GameResource::FourthPlaceD,
    GameResource::Stand1First, GameResource::ScoreBackground,
    GameResource::Stand2First, GameResource::Stand2Second,
    GameResource::Stand3First, GameResource::Stand3Second, GameResource::Stand3Third,
    GameResource::Stand4First, GameResource::Stand4Second, GameResource::Stand4Third, GameResource::Stand4Fourth,
    GameResource::ScoreOverlay
};

const wchar_t* configValueName = L"Config";
uchar defaultProfiles[CBulanciConfigStore::DefaultProfileCount][CBulanciConfigStore::ActionCount] = {
    {DIK_LEFT, DIK_RIGHT, DIK_UP, DIK_DOWN, DIK_SPACE, DIK_C},
    {DIK_S, DIK_F, DIK_E, DIK_D, DIK_A, DIK_Q},
    {DIK_J, DIK_L, DIK_I, DIK_K, DIK_M, DIK_N},
    {DIK_NUMPAD4, DIK_NUMPAD6, DIK_NUMPAD8, DIK_NUMPAD5, DIK_NUMPAD0, DIK_NUMPAD1}
};
uchar defaultPlayerColors[CBulanciConfigStore::BindingCount] = {0, 0, 2, 0, 2, 4};
uchar defaultProfileIndices[CBulanciConfigStore::BindingCount] = {0, 1, 3, 1, 2, 3};
const wchar_t* defaultPlayerNames[CBulanciConfigStore::BindingCount] = {
    L"Bul\u00edk", L"Bul\u00edk", L"Uzl\u00edk", L"Bul\u00edk", L"Uzl\u00edk", L"Mazl\u00edk"
};
const wchar_t* configEmptyString = L"";
extern const wchar_t defaultLevelGuid[] = L"0DDB62C1-2E2E-430c-A914-73AD2669796A";

inline const wchar_t* FilePathOrEmpty(const CDsString& path) {
    return path.Buffer() ? path.Buffer() : emptyFilePath;
}

static inline void CenterWindow(CDSView& dialog, CDSView* parent) {
    const CDSRect& area = parent->GetBounds();
    dialog.SetPosition((parent->Width() - dialog.Width()) / 2,
                       (parent->Height() - dialog.Height()) / 2);
    const int top = area.top;
    dialog.OffsetRectAndAdapt(area.left, top);
}

ClassRegEntry CBulanci::classInfo(ClassId, &CDSApp::classInfo, CreateObject);

extern "C" int __stdcall WinMain(HINSTANCE instance, HINSTANCE, char* commandLine, int) {
    return CDSApp::AppMain(instance, CDsShortWideConversion(commandLine).text, &CBulanci::classInfo);
}

CDSFileFind::CDSFileFind(CDsString pattern)
    : handle(INVALID_HANDLE_VALUE) {
    FindFirst(pattern);
}

CDsString CDSFileFind::GetPath() const {
    CDsString path;
    path.SetPath(FilePathOrEmpty(directory), data.cFileName);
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
        menu->SetButtonsBright(false);
        game.OpenNetworkSession();
        PostEventIfPresent(menu, CDSEventRecord::Command, GameEvent::SessionReady, 0, 0);
    } catch (CDSException* error) {
        if (HandleException(error) != CDSException::Quit)
            PostEventIfPresent(menu, CDSEventRecord::Command, GameEvent::ShowStartGame, 0, 0);
    }
    menu->SetButtonsBright(true);
}

bool CBulanci::StartGameAndShowPostMatchScore() {
    bool quit = false;
    try {
        game.StartGame();
    } catch (CDSException* error) {
        quit = HandleException(error) == CDSException::Quit;
    }
    if (!quit) {
        CScore score(&game);
        if (score.DoModal(this) == CDSEventRecord::Quit)
            PostEventIfPresent(modalView, CDSEventRecord::Command, CDSEventRecord::Quit, 0, 0);
        const CBulanciConfigStore::LobbyOptions* lobby = game.LobbySettings();
        if (lobby->sessionMode == CBulanciConfigStore::CreateGame &&
            lobby->playerCountIndex == lobby->localCountIndex)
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
        CDSReference<IDSStorage> storage;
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
            uint classId = entry->GetClassId();
            if (classId != CDSResourceSign::ClassId)
                continue;
            uint key = entry->GetResourceId();
            CDSResourceSign* sign = storage->GetResourceAs<CDSResourceSign>(key);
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

void CBulanci::BeforeCreate() {
    CBulanciConfigStore& settings = game.Settings();
    wchar_t path[ModulePathCapacity];
    if (!GetModuleFileNameW(NULL, path, ModulePathCapacity))
        CDSApiException::ThrowLastError();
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
    ushort result = dialog.DoModal(this);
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
        CSetupDlg::PreviewBalance(settings.audioBalance);
    }
}

void CBulanci::OnCommand(ushort message, uint first, uint second) {
    if (message == GameEvent::ShowMenu) {
        cursor = GunCursor;
        menu = new CMenu(first, reopenLocalSession, second != 0);
        reopenLocalSession = false;
        ushort result = menu->DoModal(this);
        delete menu;
        menu = NULL;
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
            splash.LoadSplashImage(GameResource::SplashImage, SplashDurationMs);
            splash.DoModal(this);
        }
        PostEvent(CDSEventRecord::Command, GameEvent::ShowMenu, 0, true);
    } else {
        CDSView::OnCommand(message, first, second);
    }
}

CBulanci::CBulanci()
    : CDSApp(L"Bulanci", bulanciRegistryPath) {
    EnableOptions(CustomCursor);
    menu = NULL;
    cursor = HiddenCursor;
    bounds = CDSRect(0, 0, ScreenWidth, ScreenHeight);
    reopenLocalSession = false;
    ClassRegEntry::InitializeClassIdLookup(&CDSJpegImage::classInfo);
    ClassRegEntry::InitializeClassIdLookup(&CDSFlxFile::classInfo);
    ClassRegEntry::InitializeClassIdLookup(&CDSBmpImage::classInfo);
    ClassRegEntry::InitializeClassIdLookup(&CDSMpxStream::classInfo);
    ClassRegEntry::InitializeClassIdLookup(&CDSAudioBank::classInfo);
    ClassRegEntry::InitializeClassIdLookup(&CDSDsmFile::classInfo);
    ClassRegEntry::InitializeClassIdLookup(&CLevelScript::classInfo);
    ClassRegEntry::InitializeClassIdLookup(&CPoem::classInfo);
    ClassRegEntry::InitializeClassIdLookup(&CHistoryScript::classInfo);
    ClassRegEntry::InitializeClassIdLookup(&CHelpScript::classInfo);
}

ClassRegEntry* CBulanci::GetObjectClassTable() {
    return &classInfo;
}

uint CBulanci::GetCursor(const IDSImage::Point*) {
    return cursor;
}

CBulanci::~CBulanci() {
}

CDSPtrSlotVec* CBulanci::BuildResourceBank(const uint* keys, int count, IDSStorage* storage) {
    if (!storage)
        storage = resources;
    CDSPtrSlotVec* bank = new CDSPtrSlotVec(count);
    memset(bank->Data(), 0, count * sizeof(void*));
    resourceBanks.Insert(bank, 0, true);
    while (count) {
        CDSObject* resource = storage->GetResource(keys[--count], 0);
        IDSAudioSource* audio = resource->TryCast<IDSAudioSource>();
        if (audio)
            audio->Preload();
        IDSVideoSource* video = resource->TryCast<IDSVideoSource>();
        if (video)
            video->CloseStream();
        (*bank)[count] = resource;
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
    defaultSoundBank.Reset(resources->GetResourceAs<CDSAudioBank>(GameResource::DefaultSoundBank));
    ResizeClientAndDisplayMode(ScreenWidth, ScreenHeight, CDSRasterBlit::BGRA32, true, true);
    PostEventIfPresent(this, CDSEventRecord::Command, GameEvent::ShowSplash, 0, 0);
}

void CBulanci::ReleaseResourceBank(CDSPtrSlotVec* bank) {
    for (uint remaining = bank->count; remaining; ) {
        CDSObject* resource = bank->Get<CDSObject>(--remaining);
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
        gzip.WriteBytes(&lobby, sizeof(lobby));
        gzip.WriteBytes(&round, sizeof(round));
        gzip.WriteBytes(&audioBalance, sizeof(audioBalance));
        gzip.WriteBytes(&legacyAudioSetting, sizeof(legacyAudioSetting));
        gzip.WriteBytes(&historyPage, sizeof(historyPage));
        CDsString(levelGuid).WriteNarrow(&gzip);
        levelScores.Serialize(&gzip);
        gzip.FinishStream();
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
        if (info->GetClassId() == CLevelScript::ClassId) {
            uint key = info->GetResourceId();
            CDSReference<CDSScript> script(storage->GetResourceAs<CDSScript>(key));
            int language = Level::CzechLanguage;
            script->CallExport(LevelEvent::Describe, 1, &language);
            Level* level = new Level;
            level->key = info->GetResourceId();
            level->title.Assign(reinterpret_cast<const wchar_t*>(script->GetGlobalVar(Level::Title)));
            level->sortOrder = script->GetGlobalVar(Level::SortOrder);
            level->guid.Assign(reinterpret_cast<const wchar_t*>(script->GetGlobalVar(Level::Guid)));
            level->storage.Reset(storage);
            storage->AddRef();
            levels.Insert(level, NULL, true);
        }
    }
}

void CBulanciConfigStore::BuildLevelResourceTable() {
    ClearLevels();
    EnumerateLevelScripts(dsApp->resources);
    wchar_t filename[ModulePathCapacity];
    filename[0] = 0;
    if (!GetModuleFileNameW(NULL, filename, ModulePathCapacity))
        CDSApiException::ThrowLastError();
    wchar_t* separator = wcsrchr(filename, L'\\');
    if (!separator)
        CDSApiException::ThrowFromWin32(ERROR_BAD_ENVIRONMENT);
    *separator = 0;
    CDsString pattern;
    pattern.Format(L"%s\\*.eap", filename);
    CDSFileFind files(pattern);
    while (files.Found()) {
        CDSReference<IDSStorage> pack(CBulanci::GetApp()->OpenPackStream(files.GetPath(), false, false));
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

CDSAudioPlayer* CBulanci::CreateAudioPlayerFromResource(uint channel, uint key, uint pan,
                                                       IDSEventHandler* receiver, bool preload) {
    CDSObject* resource = CBulanci::GetApp()->game.GetResource(key);
    CDSReference<IDSAudioSource> audio(resource, IDSAudioSource::interfaceInfo);
    audio->Preload();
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
        if (CMsgDialog::ShowModal(error->GetMessageText()) == CDSEventRecord::Quit)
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

void CBulanci::HandleEvent(CDSEventRecord* event) {
    CDSApp::HandleEvent(event);
}

void CBulanci::Render() {
    CDSApp::Render();
}

CBulanciConfigStore::LobbyOptions* CBulanci::GetLobbySettings() {
    return game.LobbySettings();
}
