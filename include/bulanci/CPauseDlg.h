#pragma once

#include "CWindow.h"

class CButton;
class CGame;

class CPauseDlg : public CWindow {
    enum { DialogWidth = 306, DialogHeight = 90, ChatHeight = 200 };
    enum { PauseOptions = CenterHorizontally | CenterVertically | Menu };

    CGame* game;
    CButton* pauseButton;
    CButton* resumeButton;

    void ShowSetup();
public:
    enum { ClassId = 0x808 };
    static ClassRegEntry classInfo;

    CPauseDlg() {}

    virtual bool OnKeyDown(uchar key, bool systemKey);
    virtual void OnEvent(ushort message, uint peer, uint paused);
    virtual void OnCommand(ushort command, uint first, uint second);
    virtual ClassRegEntry* GetObjectClassTable();
    static void* CreateObject();

    explicit CPauseDlg(CGame* currentGame);
};

STATIC_ASSERT(sizeof(CPauseDlg) == 0x7c);
