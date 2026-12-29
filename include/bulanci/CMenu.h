#ifndef _C_MENU
#define _C_MENU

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
    enum { MenuOptions = Focusable | 0x20, SwitchGroup = 1 };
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
    // !DECL 0x00424010 BEGIN
    void EnableBackgroundState(bool enabled);
    // !DECL 0x00424010 END
    // !DECL 0x00423f70 BEGIN
    void EnableAnimations(bool enabled);
    // !DECL 0x00423f70 END
    // !DECL 0x004251d0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x004251d0 END
    // !DECL 0x004252a0 BEGIN
    void LoadBackgroundMusic(uint resource);
    // !DECL 0x004252a0 END
    // !DECL 0x004252f0 BEGIN
    void SetDayNightBackground(bool isNight);
    // !DECL 0x004252f0 END
    // !DECL 0x00425400 BEGIN
    void UpdateDayNight(bool force);
    // !DECL 0x00425400 END
    // !DECL 0x00423a00 BEGIN
    void CloseCurrentSubScreen(bool restoreTab);
    // !DECL 0x00423a00 END
    // !DECL 0x00423fa0 BEGIN
    void CMenu_SetButtonsBright(bool bright);
    // !DECL 0x00423fa0 END
    // !DECL 0x00424080 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x00424080 END
    // !DECL 0x00424520 BEGIN
    CMenu();
    // !DECL 0x00424520 END
    // !DECL 0x004245b0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004245b0 END
    // !DECL 0x004245d0 BEGIN
    // !DECL 0x004245d0 END
    // !DECL 0x004245e0 BEGIN
    // !DECL 0x004245e0 END
    // !DECL 0x004245f0 BEGIN
    // !DECL 0x004245f0 END
    // !DECL 0x00424600 BEGIN
    // !DECL 0x00424600 END
    // !DECL 0x00424e70 BEGIN
    virtual ~CMenu();
    // !DECL 0x00424e70 END
    // !DECL 0x00424f50 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x00424f50 END
    // !DECL 0x00424fa0 BEGIN
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    // !DECL 0x00424fa0 END
    // !DECL 0x00425240 BEGIN
    // !DECL 0x00425240 END
    // !DECL 0x00425340 BEGIN
    void DispatchHotkey(ushort command, int sample);
    // !DECL 0x00425340 END
    // !DECL 0x00425870 BEGIN
    void LoadBackgroundResource(uint resource);
    // !DECL 0x00425870 END
    // !DECL 0x00425970 BEGIN
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    // !DECL 0x00425970 END

    // !DECL 0x004265e0 BEGIN
    CMenu(uint initialTab, bool reopenSession, bool afterSplash);
    // !DECL 0x004265e0 END
};
STATIC_ASSERT(sizeof(CMenu) == 0xe4);

#endif
