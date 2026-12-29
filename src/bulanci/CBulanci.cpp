#include "CBulanci.h"
#include "CDSJpegImage.h"
#include "GameResource.h"
#include "CDSGZipStream.h"
#include "CDSException.h"
#include "IDSStream.h"
#include "CDSFlxFile.h"
#include "IDSAudioSource.h"
#include <string.h>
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
#include <stdlib.h>

const wchar_t* CBulanci::registryKey = L"Software\\SleepTeam\\Bulanci";
uint CBulanci::startupResources[] = {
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

const wchar_t* emptyFilePath = L"";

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
    : CDSApp(L"Bulanci", registryKey) {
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
    BuildResourceBank(startupResources, _countof(startupResources), NULL);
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

CDSAudioPlayer* CBulanci::CreateAudioPlayerFromResource(uint channel, uint key, uint pan,
                                                       IDSEventHandler* receiver, bool preload) {
    CDSObject* resource = CBulanci::GetApp()->game.GetResource(key);
    CDSReference<IDSAudioSource> audio(resource, IDSAudioSource::interfaceInfo);
    audio->Preload();
    return CDSAudioPlayer::Create(channel, audio, pan, receiver, preload);
}

CDSFileFind::~CDSFileFind() {
    Close();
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

void CBulanci::HandleEvent(CDSEventRecord* event) {
    CDSApp::HandleEvent(event);
}

void CBulanci::Render() {
    CDSApp::Render();
}

CBulanciConfigStore::LobbyOptions* CBulanci::GetLobbySettings() {
    return game.LobbySettings();
}
