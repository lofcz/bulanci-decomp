#pragma once

#include "CControls.h"
#include "IDSStream.h"

class CDSAudioPlayer;
class CRuch;
class CSwitch;

class CMenu : public CDSView, public IDSUpdated {
    enum TabIndex { NoTab = -1, StartTab, HistoryTab, ExitTab, TabCount };
    enum { TabCapacity = 4, TabImageCount = TabCount * 2, AnimationCount = 4 };
    enum { DayStartHour = 6, NightStartHour = 22, DimmedOpacity = 80 };
    enum { FadeTimer = 0, FadeIntervalMs = 120, FadedVolume = 70, FullVolume = 100 };
    enum { MenuOptions = Focusable | Menu, SwitchGroup = 1 };
    enum BackgroundResource {
        NightOverlay = 0x10139, MenuFrame = 0x1013b,
        StartBackground, ExitBackground, HistoryBackground,
        DayMusic = 0x10149, NightMusic
    };

    struct Tab {
        CDSBitmap* normal;
        CDSBitmap* selected;
    };
    static uint TabImageId(TabIndex tab, bool selected) {
        return menuTabImages[2 * tab + selected];
    }

    TabIndex activeTab;
    CDSView* currentScreen;
    CDSBitmap* background;
    CDSBitmap* foreground;
    Tab tabs[TabCapacity];
    CSwitch* switches[TabCapacity];
    CDSStreamReference<CDSAudioPlayer> music;
    CDSStreamReference<CDSAudioPlayer> exitSound;
    CDSBitmap* nightOverlay;
    ushort exitCommand;
    CRuch* animations[AnimationCount];
    bool reopenLocalSession;
    bool night;
    bool backgroundEnabled;
public:
    enum { ClassId = 0x7d4 };

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    void EnableBackgroundState(bool enabled);
    void EnableAnimations(bool enabled);
    static void* __cdecl CreateObject();
    void LoadBackgroundMusic(uint resource);
    void SetDayNightBackground(bool isNight);
    void UpdateDayNight(bool force);
    void CloseCurrentSubScreen(bool restoreTab);
    void CMenu_SetButtonsBright(bool bright);
    virtual void OnTimer(uint index);
    CMenu();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CMenu();
    virtual void OnEvent(ushort message, uint first, uint second);
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    void DispatchHotkey(ushort command, int sample);
    void LoadBackgroundResource(uint resource);
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);

    CMenu(uint initialTab, bool reopenSession, bool afterSplash);
};
STATIC_ASSERT(sizeof(CMenu) == 0xe4);
