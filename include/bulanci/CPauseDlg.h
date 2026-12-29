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
    DS_DECLARE_CLASS(0x808);

    CPauseDlg() {}

    virtual bool OnKeyDown(uchar key, bool systemKey);
    virtual void OnEvent(ushort message, uint peer, uint paused);
    virtual void OnCommand(ushort command, uint first, uint second);
    virtual ClassRegEntry* GetObjectClassTable();

    explicit CPauseDlg(CGame* currentGame);
};

C_ASSERT(sizeof(CPauseDlg) == 0x7c);
