#pragma once

#include "CWindow.h"

class CPauseDlg : public CWindow {
    enum { DialogWidth = 306, DialogHeight = 90, ChatHeight = 200 };
    enum { PauseOptions = CenterHorizontally | CenterVertically | 0x20 };

    CGame* game;
    CButton* pauseButton;
    CButton* resumeButton;

    void ShowSetup();
public:
    enum { ClassId = 0x808 };

    CPauseDlg() {}

    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    virtual void OnEvent(ushort message, uint slot, uint paused);
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort command, uint first, uint second);
    virtual ClassRegEntry* GetObjectClassTable();
    static void* CreateObject();

    explicit CPauseDlg(CGame* currentGame);
};

STATIC_ASSERT(sizeof(CPauseDlg) == 0x7c);
