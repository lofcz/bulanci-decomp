#pragma once

#include "CControls.h"
#include "IDSStream.h"

class CDSAudioPlayer;
class CRuch;
class CSwitch;

class CMenu : public CDSView, public IDSUpdated {
    enum TabIndex { NoTab = -1, StartTab, HistoryTab, ExitTab, HelpTab, TabCapacity };
    enum { TabCount = ExitTab + 1, TabImageCount = TabCount * 2, ScratchCount = 4 };
    enum { DayStartHour = 6, NightStartHour = 22, DimmedOpacity = 80 };
    enum { FadeTimer = 0, FadeIntervalMs = 120, FadedVolume = 70, FullVolume = 100 };
    enum { MenuOptions = Focusable | Menu, SwitchGroup = 1 };

    struct Tab {
        CDSBitmap* normal;
        CDSBitmap* selected;

        void Select() {
            normal->Hide();
            selected->Show();
        }
    };
    struct TabImages {
        uint normal;
        uint selected;
    };
    static TabImages tabImages[TabCount];

    enum { SwitchX = 35, FirstSwitchY = 37, TabSpacing = 84, CaptionX = 100, CaptionInset = 18 };

    static int SwitchY(TabIndex tab) { return FirstSwitchY + TabSpacing * tab; }
    static int CaptionY(TabIndex tab) { return SwitchY(tab) + CaptionInset; }

    TabIndex activeTab;
    CWindow* currentScreen;
    CDSBitmap* tabArtwork;
    CDSBitmap* menuFrame;
    Tab tabs[TabCapacity];
    CSwitch* switches[TabCapacity];
    CDSReference<CDSAudioPlayer> music;
    CDSReference<CDSAudioPlayer> transitionSound;
    CDSBitmap* nightOverlay;
    ushort pendingModalResult;
    CRuch* scratches[ScratchCount];
    bool reopenLocalSession;
    bool night;
    bool backgroundEnabled;

    void AttachScreen();

public:
    DS_DECLARE_CLASS(CMenu);

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    void EnableBackgroundState(bool enabled);
    void EnableAnimations(bool enabled);
    void LoadBackgroundMusic(uint resource);
    void SetDayNightBackground(bool isNight);
    void UpdateDayNight(bool force);
    void CloseCurrentSubScreen(bool restoreTab);
    void SetButtonsBright(bool bright);
    virtual void OnTimer(uint index);
    CMenu();
    virtual ~CMenu();
    virtual void OnEvent(ushort message, uint first, uint second);
    virtual bool OnKeyDown(uchar key, bool systemKey);
    void CloseAfterSound(ushort result, int sample);
    void LoadBackgroundResource(uint resource);
    virtual void OnCommand(ushort message, uint first, uint second);

    CMenu(uint initialTab, bool reopenSession, bool afterSplash);
};
C_ASSERT(sizeof(CMenu) == 0xe4);
