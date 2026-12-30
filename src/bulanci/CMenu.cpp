#include "CMenu.h"
#include "CDSClassRegistry.h"
#include "GameEvent.h"
#include "CDSStaticTexts.h"
#include "CDSBitmap.h"
#include "GameSound.h"
#include "GameSample.h"
#include "CBulanci.h"
#include "CSwitch.h"
#include "CRuch.h"
#include "CDate.h"
#include "CHistoryDlg.h"
#include "CExitDlg.h"
#include "CStartGame1.h"
#include "CPoemScroller.h"
#include "GameResource.h"
#include <string.h>

CMenu::TabImages CMenu::tabImages[TabCount] = {
    { GameResource::StartImage, GameResource::StartSelectedImage },
    { GameResource::HistoryImage, GameResource::HistorySelectedImage },
    { GameResource::ExitImage, GameResource::ExitSelectedImage }
};

void CMenu::CloseCurrentSubScreen(bool restoreTab) {
    if (restoreTab && activeTab >= StartTab && activeTab < TabImageCount) {
        tabs[activeTab].normal->Show();
        tabs[activeTab].selected->Hide();
    }
    if (currentScreen) {
        switch (activeTab) {
        case StartTab:
            currentScreen->SaveViewData(CBulanci::GetApp()->GetLobbySettings());
            break;
        case HistoryTab:
            CBulanci::GetApp()->GetGame()->Settings().historyPage =
                static_cast<CHistoryDlg*>(currentScreen)->PageIndex();
            break;
        }
        DetachChild(currentScreen);
        delete currentScreen;
        currentScreen = NULL;
        activeTab = NoTab;
    }
}

void CMenu::EnableAnimations(bool enabled) {
    for (int i = 0; i < ScratchCount; ++i)
        if (scratches[i])
            scratches[i]->SetEnabled(enabled);
}

void CMenu::SetButtonsBright(bool bright) {
    CDSBitmap* buttons[] = {
        switches[HistoryTab], switches[ExitTab], tabs[HistoryTab].normal, tabs[ExitTab].normal
    };
    for (int i = 0; i < int(_countof(buttons)); ++i) {
        CDSBitmap* button = buttons[i];
        button->GetImage()->opacity = bright ? ControlColor::Opaque : DimmedOpacity;
        button->Invalidate(NULL, false);
    }
}

void CMenu::EnableBackgroundState(bool enabled) {
    if (backgroundEnabled != enabled) {
        backgroundEnabled = enabled;
        if (enabled && !music->IsActive())
            music->Play(true);
        if (GetEventSlot(FadeTimer)->IsSuspended())
            ResumeSlot(FadeTimer, EventSlot::Now);
        if (!backgroundEnabled)
            EnableAnimations(false);
    }
}

void CMenu::OnTimer(uint) {
    int volume = music->GetVolumePercent();
    if (backgroundEnabled) {
        if (++volume > FullVolume)
            volume = FullVolume;
        music->SetVolumePercent(volume);
        if (volume == FullVolume) {
            SuspendSlot(FadeTimer);
            EnableAnimations(true);
        }
    } else {
        if (--volume < FadedVolume)
            volume = FadedVolume;
        music->SetVolumePercent(volume);
        if (volume == FadedVolume) {
            SuspendSlot(FadeTimer);
            music->Stop(true);
        }
    }
}

CMenu::CMenu() {}

CMenu::~CMenu() {
    if (transitionSound)
        transitionSound->ClearReceiver();
    CloseCurrentSubScreen(false);
    if (music)
        music->Stop(true);
}

void CMenu::OnEvent(ushort message, uint first, uint second) {
    if (message == CDSEventRecord::SoundEnded) {
        EndModal(pendingModalResult);
        transitionSound.Clear();
    } else {
        CDSView::OnCommand(message, first, second);
    }
}

bool CMenu::OnKeyDown(uchar key, bool systemKey) {
    if (CDSView::OnKeyDown(key, systemKey))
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

void CMenu::CloseAfterSound(ushort result, int sample) {
    pendingModalResult = result;
    if (!transitionSound) {
        EnableBackgroundState(false);
        transitionSound.Reset(GameSound::CreateSamplePlayer(
            GameSound::EffectsChannel, NULL, sample, DSBPAN_CENTER, this));
        transitionSound->AddRef();
        GameSound::PlayAndRelease(transitionSound);
        for (int i = 0; i < TabCount; ++i)
            switches[i]->Disable();
    }
}

void CMenu::LoadBackgroundResource(uint resource) {
    IDSStorage* resources = dsApp->resources;
    CDSImage::RasterRef image(resources->GetResource(resource, NULL));
    if (tabArtwork) {
        DetachChild(tabArtwork);
        tabArtwork->ReleaseObject();
    }
    tabArtwork = new CDSBitmap(
        CBulanci::ScreenWidth - image->dimensions.x, CBulanci::ScreenHeight - image->dimensions.y, image);
    CDSView* anchor = static_cast<CDSView*>(menuFrame->NextLink());
    AddChild(tabArtwork, anchor);
}

inline void CMenu::AttachScreen() {
    AddChild(currentScreen, scratches[0]);
}

void CMenu::OnCommand(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::ShowStartGame:
        CloseCurrentSubScreen(true);
        tabs[StartTab].Select();
        LoadBackgroundResource(GameResource::StartBackground);
        currentScreen = new CStartGame1;
        AttachScreen();
        GameSound::PlayAndRelease(GameSound::CreateCue(GameSample::StartGame));
        activeTab = StartTab;
        if (reopenLocalSession) {
            currentScreen->PostEvent(CDSEventRecord::Command, GameEvent::OpenSession, 0, 0);
            reopenLocalSession = false;
        }
        break;
    case GameEvent::ShowHistory: {
        CloseCurrentSubScreen(true);
        tabs[HistoryTab].Select();
        LoadBackgroundResource(GameResource::HistoryBackground);
        CHistoryDlg* history = new CHistoryDlg;
        currentScreen = history;
        history->LoadHistoryPage(CBulanci::GetApp()->GetGame()->Settings().historyPage);
        AttachScreen();
        GameSound::PlayAndRelease(GameSound::CreateCue(GameSample::History));
        activeTab = HistoryTab;
        break;
    }
    case GameEvent::ShowExit:
        CloseCurrentSubScreen(true);
        tabs[ExitTab].Select();
        LoadBackgroundResource(GameResource::ExitBackground);
        currentScreen = new CExitDlg;
        AttachScreen();
        GameSound::PlayAndRelease(GameSound::CreateCue(GameSample::Exit));
        activeTab = ExitTab;
        break;
    case GameEvent::OpenSession:
        CloseCurrentSubScreen(false);
        CBulanci::GetApp()->OpenNetworkSession();
        break;
    case GameEvent::SessionReady:
        CloseAfterSound(GameEvent::Play, GameSample::Play);
        break;
    case CDSEventRecord::Quit:
        CloseAfterSound(GameEvent::Exit, GameSample::Quit);
        break;
    default:
        CDSView::OnCommand(message, first, second);
    }
}

CMenu::CMenu(uint initialTab, bool reopenSession, bool) {
    activeTab = NoTab;
    currentScreen = NULL;
    tabArtwork = NULL;
    bounds.SetOrigin(0, 0);
    bounds.SetCorner(CBulanci::ScreenWidth, CBulanci::ScreenHeight);
    EnableEvents(CDSEventRecord::AllEvents);
    EnableOptions(MenuOptions);
    reopenLocalSession = reopenSession;

    IDSStorage* resources = dsApp->resources;
    CDSImage::RasterRef frame(resources->GetResource(GameResource::MenuFrame, NULL));
    AddChild(menuFrame = new CDSBitmap(0, 0, frame));
    AddChild(
        switches[StartTab] = new CSwitch(SwitchX, SwitchY(StartTab), SwitchGroup, GameEvent::ShowStartGame));
    AddChild(switches[HistoryTab] =
                 new CSwitch(SwitchX, SwitchY(HistoryTab), SwitchGroup, GameEvent::ShowHistory));
    AddChild(switches[ExitTab] = new CSwitch(SwitchX, SwitchY(ExitTab), SwitchGroup, GameEvent::ShowExit));

    CDSImage::RasterRef image;
    AddChild(tabs[StartTab].normal = new CDSBitmap(
                 CaptionX, CaptionY(StartTab),
                 image.AssignResource(resources->GetResource(tabImages[StartTab].normal, NULL))));
    AddChild(tabs[StartTab].selected = new CDSBitmap(
                 CaptionX, CaptionY(StartTab),
                 image.AssignResource(resources->GetResource(tabImages[StartTab].selected, NULL))));
    AddChild(tabs[HistoryTab].normal = new CDSBitmap(
                 CaptionX, CaptionY(HistoryTab),
                 image.AssignResource(resources->GetResource(tabImages[HistoryTab].normal, NULL))));
    AddChild(tabs[HistoryTab].selected = new CDSBitmap(
                 CaptionX, CaptionY(HistoryTab),
                 image.AssignResource(resources->GetResource(tabImages[HistoryTab].selected, NULL))));
    AddChild(tabs[ExitTab].normal = new CDSBitmap(
                 CaptionX, CaptionY(ExitTab),
                 image.AssignResource(resources->GetResource(tabImages[ExitTab].normal, NULL))));
    AddChild(tabs[ExitTab].selected = new CDSBitmap(
                 CaptionX, CaptionY(ExitTab),
                 image.AssignResource(resources->GetResource(tabImages[ExitTab].selected, NULL))));
    tabs[StartTab].selected->Hide();
    tabs[HistoryTab].selected->Hide();
    tabs[ExitTab].selected->Hide();

    AddChild(nightOverlay = new CDSBitmap(
                 610, 0, image.AssignResource(resources->GetResource(GameResource::NightOverlay, NULL))));
    AddChild(new CPoemScroller);
    AddChild(
        new CStaticText(CDSImage::Point(230, 575), gameTexts[GameText::Version], 1, GameResource::MenuFont));
    memset(scratches, 0, sizeof(scratches));
    for (int i = 0; i < ScratchCount; ++i)
        AddChild(scratches[i] = new CRuch);
    EnableAnimations(false);
    backgroundEnabled = false;
    RegisterEventSlot(FadeTimer, FadeIntervalMs, EventSlot::PausedPeriodic);
    UpdateDayNight(true);
    if (initialTab <= ExitTab)
        switches[initialTab]->Click();
}

void CMenu::LoadBackgroundMusic(uint resource) {
    music.Reset(GameSound::CreateResourcePlayer(
        GameSound::MusicChannel, resource, DSBPAN_CENTER, NULL, true));
    music->SetVolumePercent(FadedVolume);
    EnableBackgroundState(true);
}

void CMenu::SetDayNightBackground(bool isNight) {
    night = isNight;
    if (night) {
        LoadBackgroundMusic(GameResource::NightMusic);
        nightOverlay->Show();
    } else {
        LoadBackgroundMusic(GameResource::DayMusic);
        nightOverlay->Hide();
    }
}

void CMenu::UpdateDayNight(bool force) {
    int hour = CDateTime::LocalTime().time.Hour();
    bool isNight = hour < DayStartHour || hour >= NightStartHour;
    if (isNight != night || force)
        SetDayNightBackground(isNight);
}

DS_IMPLEMENT_CLASS(CMenu, CDSView);

CDSObject* CMenu::GetOwner() {
    return this;
}

void CMenu::ReleaseObject() {
    delete this;
}
