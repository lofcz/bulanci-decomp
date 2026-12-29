#include "CMenu.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "GameEvent.h"
#include "CDSStaticTexts.h"
#include "CDSBitmap.h"
#include "CDSAudioPlayer.h"
#include "CDSAudioBank.h"
#include "CBulanci.h"
#include "CSwitch.h"
#include "CRuch.h"
#include "CDate.h"
#include "CHistoryDlg.h"
#include "CExitDlg.h"
#include "CStartGame1.h"
#include "CPoemScroller.h"
#include <string.h>
// !PROLOGUE END

namespace {
    enum TabImage {
        StartImage = 0x10093, StartSelectedImage,
        HistoryImage = 0x10043, HistorySelectedImage,
        ExitImage = 0x1004b, ExitSelectedImage
    };
}

uint menuTabImages[6] = {
    StartImage, StartSelectedImage, HistoryImage, HistorySelectedImage, ExitImage, ExitSelectedImage
};

// !FUNC 0x00423a00 BEGIN
void CMenu::CloseCurrentSubScreen(bool restoreTab) {
    if (restoreTab && activeTab >= StartTab && activeTab < TabImageCount) {
        tabs[activeTab].normal->Show();
        tabs[activeTab].selected->Hide();
    }
    if (currentScreen) {
        switch (activeTab) {
        case StartTab:
            currentScreen->SaveViewData(static_cast<CBulanci*>(dsApp)->GetLobbySettings());
            break;
        case HistoryTab:
            static_cast<CBulanci*>(dsApp)->GetGame()->Settings().historyPage =
                static_cast<CHistoryDlg*>(currentScreen)->PageIndex();
            break;
        }
        DetachChild(currentScreen);
        delete currentScreen;
        currentScreen = 0;
        activeTab = NoTab;
    }
}
// !FUNC 0x00423a00 END

// !FUNC 0x00423f70 BEGIN
void CMenu::EnableAnimations(bool enabled) {
    for (int i = 0; i < AnimationCount; ++i)
        if (animations[i])
            animations[i]->SetEnabled(enabled);
}
// !FUNC 0x00423f70 END

// !FUNC 0x00423fa0 BEGIN
void CMenu::CMenu_SetButtonsBright(bool bright) {
    CDSBitmap* buttons[] = {
        switches[HistoryTab], switches[ExitTab], tabs[HistoryTab].normal, tabs[ExitTab].normal
    };
    for (int i = 0; i < int(sizeof(buttons) / sizeof(*buttons)); ++i) {
        CDSBitmap* button = buttons[i];
        button->GetImage()->opacity = bright ? ControlColor::Opaque : DimmedOpacity;
        button->Invalidate(0, false);
    }
}
// !FUNC 0x00423fa0 END

// !FUNC 0x00424010 BEGIN
void CMenu::EnableBackgroundState(bool enabled) {
    if (backgroundEnabled != enabled) {
        backgroundEnabled = enabled;
        if (enabled && !music->IsActive())
            music->CDSAudioPlayer_Play(true);
        if (Scheduler_GetEventSlot(FadeTimer)->IsSuspended())
            Scheduler_ResumeSlot(FadeTimer, EventSlot::Now);
        if (!backgroundEnabled)
            EnableAnimations(false);
    }
}
// !FUNC 0x00424010 END

// !FUNC 0x00424080 BEGIN
void CMenu::OnTimer(uint) {
    int volume = music->GetVolumePercent();
    if (backgroundEnabled) {
        if (++volume > FullVolume)
            volume = FullVolume;
        music->SetVolumePercent(volume);
        if (volume == FullVolume) {
            Scheduler_SuspendSlot(FadeTimer);
            EnableAnimations(true);
        }
    } else {
        if (--volume < FadedVolume)
            volume = FadedVolume;
        music->SetVolumePercent(volume);
        if (volume == FadedVolume) {
            Scheduler_SuspendSlot(FadeTimer);
            music->CDSAudioPlayer_Stop(true);
        }
    }
}
// !FUNC 0x00424080 END

// !FUNC 0x00424520 BEGIN
CMenu::CMenu() {}
// !FUNC 0x00424520 END

// !FUNC 0x004245b0 BEGIN
ClassRegEntry* CMenu::GetObjectClassTable() {
    return &menuClass;
}
// !FUNC 0x004245b0 END

// !FUNC 0x004245d0 BEGIN
// !FUNC 0x004245d0 END

// !FUNC 0x004245e0 BEGIN
// !FUNC 0x004245e0 END

// !FUNC 0x004245f0 BEGIN
// !FUNC 0x004245f0 END

// !FUNC 0x00424600 BEGIN
// !FUNC 0x00424600 END

// !FUNC 0x00424e70 BEGIN
CMenu::~CMenu() {
    if (exitSound)
        exitSound->ClearReceiver();
    CloseCurrentSubScreen(false);
    if (music)
        music->CDSAudioPlayer_Stop(true);
}
// !FUNC 0x00424e70 END

// !FUNC 0x00424f50 BEGIN
void CMenu::OnEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::SoundEnded) {
        EndModal(exitCommand);
        exitSound.Clear();
    } else {
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
    }
}
// !FUNC 0x00424f50 END

// !FUNC 0x00424fa0 BEGIN
bool CMenu::CDSView_OnKeyDown(uchar key, bool systemKey) {
    if (CDSView::CDSView_OnKeyDown(key, systemKey))
        return true;
    switch (key) {
    case 'X':
        if (systemKey)
            PostEvent(CDSEventRecord::Command, CDSEventRecord::Quit, 0, 0);
        return systemKey;
    case 'S':
        switches[StartTab]->Click();
        return true;
    case 'H':
        switches[HistoryTab]->Click();
        return true;
    case 'K':
        switches[ExitTab]->Click();
        return true;
    }
    return false;
}
// !FUNC 0x00424fa0 END

// !FUNC 0x004251d0 BEGIN
void* __cdecl CMenu::CreateObject() {
    return new CMenu;
}
// !FUNC 0x004251d0 END

// !FUNC 0x00425240 BEGIN
// !FUNC 0x00425240 END

// !FUNC 0x00425340 BEGIN
void CMenu::DispatchHotkey(ushort command, int sample) {
    exitCommand = command;
    if (!exitSound) {
        EnableBackgroundState(false);
        exitSound.Reset(CDSAudioBank::TriggerBankSample(
            CDSAudioPlayer::EffectsChannel, 0, sample, 0, this, true));
        exitSound->AddRef();
        CDSAudioPlayer::PlayAndRelease(exitSound, false);
        for (int i = 0; i < TabCount; ++i)
            switches[i]->CDSView_DisableWidget();
    }
}
// !FUNC 0x00425340 END

// !FUNC 0x00425870 BEGIN
void CMenu::LoadBackgroundResource(uint resource) {
    IDSStorage* resources = dsApp->resources;
    CDSImage::RasterRef image(resources->GetResource(resource, 0));
    if (background) {
        DetachChild(background);
        background->ReleaseObject();
    }
    background = new CDSBitmap(CBulanci::ScreenWidth - image->dimensions.x,
                               CBulanci::ScreenHeight - image->dimensions.y, image);
    CDSView* anchor = static_cast<CDSView*>(foreground->NextLink());
    CDSView_AddChild(background, anchor);
}
// !FUNC 0x00425870 END

// !FUNC 0x00425970 BEGIN
void CMenu::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::ShowStartGame:
        CloseCurrentSubScreen(true);
        tabs[StartTab].normal->Hide();
        tabs[StartTab].selected->Show();
        LoadBackgroundResource(StartBackground);
        currentScreen = new CStartGame1;
        CDSView_AddChild(currentScreen, animations[0]);
        CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
            CDSAudioPlayer::EffectsChannel, 0, CDSAudioBank::StartGameSample, 0, 0, true), false);
        activeTab = StartTab;
        if (reopenLocalSession) {
            currentScreen->PostEvent(CDSEventRecord::Command, GameEvent::OpenSession, 0, 0);
            reopenLocalSession = false;
        }
        break;
    case GameEvent::ShowHistory:
        CloseCurrentSubScreen(true);
        tabs[HistoryTab].normal->Hide();
        tabs[HistoryTab].selected->Show();
        LoadBackgroundResource(HistoryBackground);
        currentScreen = new CHistoryDlg;
        static_cast<CHistoryDlg*>(currentScreen)->LoadHistoryPage(
            static_cast<CBulanci*>(dsApp)->GetGame()->Settings().historyPage);
        CDSView_AddChild(currentScreen, animations[0]);
        CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
            CDSAudioPlayer::EffectsChannel, 0, CDSAudioBank::HistorySample, 0, 0, true), false);
        activeTab = HistoryTab;
        break;
    case GameEvent::ShowExit:
        CloseCurrentSubScreen(true);
        tabs[ExitTab].normal->Hide();
        tabs[ExitTab].selected->Show();
        LoadBackgroundResource(ExitBackground);
        currentScreen = new CExitDlg;
        CDSView_AddChild(currentScreen, animations[0]);
        CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
            CDSAudioPlayer::EffectsChannel, 0, CDSAudioBank::ExitSample, 0, 0, true), false);
        activeTab = ExitTab;
        break;
    case GameEvent::OpenSession:
        CloseCurrentSubScreen(false);
        static_cast<CBulanci*>(dsApp)->OpenNetworkSession();
        break;
    case GameEvent::SessionReady:
        DispatchHotkey(GameEvent::Play, CDSAudioBank::PlaySample);
        break;
    case CDSEventRecord::Quit:
        DispatchHotkey(GameEvent::Exit, CDSAudioBank::QuitSample);
        break;
    default:
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
    }
}
// !FUNC 0x00425970 END

// !FUNC 0x004265e0 BEGIN
CMenu::CMenu(uint initialTab, bool reopenSession, bool) {
    activeTab = NoTab;
    currentScreen = 0;
    background = 0;
    bounds.SetOrigin(0, 0);
    bounds.SetCorner(CBulanci::ScreenWidth, CBulanci::ScreenHeight);
    EnableEvents(CDSEventRecord::AllEvents);
    EnableOptions(MenuOptions);
    reopenLocalSession = reopenSession;

    IDSStorage* resources = dsApp->resources;
    CDSImage::RasterRef frame(resources->GetResource(MenuFrame, 0));
    CDSView_AddChild(foreground = new CDSBitmap(0, 0, frame), 0);
    CDSView_AddChild(switches[StartTab] = new CSwitch(35, 37, SwitchGroup, GameEvent::ShowStartGame), 0);
    CDSView_AddChild(switches[HistoryTab] = new CSwitch(35, 121, SwitchGroup, GameEvent::ShowHistory), 0);
    CDSView_AddChild(switches[ExitTab] = new CSwitch(35, 205, SwitchGroup, GameEvent::ShowExit), 0);

    CDSImage::RasterRef image;
    CDSView_AddChild(tabs[StartTab].normal = new CDSBitmap(100, 55,
        image.AssignResource(resources->GetResource(TabImageId(StartTab, false), 0))), 0);
    CDSView_AddChild(tabs[StartTab].selected = new CDSBitmap(100, 55,
        image.AssignResource(resources->GetResource(TabImageId(StartTab, true), 0))), 0);
    CDSView_AddChild(tabs[HistoryTab].normal = new CDSBitmap(100, 139,
        image.AssignResource(resources->GetResource(TabImageId(HistoryTab, false), 0))), 0);
    CDSView_AddChild(tabs[HistoryTab].selected = new CDSBitmap(100, 139,
        image.AssignResource(resources->GetResource(TabImageId(HistoryTab, true), 0))), 0);
    CDSView_AddChild(tabs[ExitTab].normal = new CDSBitmap(100, 223,
        image.AssignResource(resources->GetResource(TabImageId(ExitTab, false), 0))), 0);
    CDSView_AddChild(tabs[ExitTab].selected = new CDSBitmap(100, 223,
        image.AssignResource(resources->GetResource(TabImageId(ExitTab, true), 0))), 0);
    tabs[StartTab].selected->Hide();
    tabs[HistoryTab].selected->Hide();
    tabs[ExitTab].selected->Hide();

    CDSView_AddChild(nightOverlay = new CDSBitmap(610, 0,
        image.AssignResource(resources->GetResource(NightOverlay, 0))), 0);
    CDSView_AddChild(new CPoemScroller, 0);
    CDSView_AddChild(new CStaticText(CDSImage::Point(230, 575), gameTexts[GameText::Version], 1, CStaticText::MenuFont), 0);
    memset(animations, 0, sizeof(animations));
    for (int i = 0; i < AnimationCount; ++i)
        CDSView_AddChild(animations[i] = new CRuch, 0);
    EnableAnimations(false);
    backgroundEnabled = false;
    Scheduler_RegisterEventSlot(FadeTimer, FadeIntervalMs,
                                EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat);
    UpdateDayNight(true);
    if (initialTab <= ExitTab)
        switches[initialTab]->Click();
}
// !FUNC 0x004265e0 END

// !FUNC 0x004252a0 BEGIN
void CMenu::LoadBackgroundMusic(uint resource) {
    music.Reset(CBulanci::CreateAudioPlayerFromResource(CDSAudioPlayer::MusicChannel, resource, 0, 0, true));
    music->SetVolumePercent(FadedVolume);
    EnableBackgroundState(true);
}
// !FUNC 0x004252a0 END

// !FUNC 0x004252f0 BEGIN
void CMenu::SetDayNightBackground(bool isNight) {
    night = isNight;
    if (night) {
        LoadBackgroundMusic(NightMusic);
        nightOverlay->Show();
    } else {
        LoadBackgroundMusic(DayMusic);
        nightOverlay->Hide();
    }
}
// !FUNC 0x004252f0 END

// !FUNC 0x00425400 BEGIN
void CMenu::UpdateDayNight(bool force) {
    int hour = CDateTime::LocalTime().time.Hour();
    bool isNight = hour < DayStartHour || hour >= NightStartHour;
    if (isNight != night || force)
        SetDayNightBackground(isNight);
}
// !FUNC 0x00425400 END

// !FUNC 0x0047c170 BEGIN
ClassRegEntry menuClass(CMenu::ClassId, &viewClass, CMenu::CreateObject);
// !FUNC 0x0047c170 END

// !FUNC 0x0047e430 BEGIN
// !FUNC 0x0047e430 END

CDSObject* CMenu::GetOwner() {
    return this;
}

void CMenu::ReleaseObject() {
    delete this;
}
