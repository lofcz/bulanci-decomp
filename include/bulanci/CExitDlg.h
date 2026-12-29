#pragma once

#include "CWindow.h"

class CAnim;
class CStaticText;

class CExitDlg : public CWindow {
    enum { PanelLeft = 221, PanelTop = 24 };
    CAnim* centrumLogo;
    uint reserved;
    CStaticText* startsLeftLabel;

public:
    DS_DECLARE_CLASS(CExitDlg);

    virtual void OnCommand(ushort message, uint first, uint second);
    CExitDlg();
};
C_ASSERT(sizeof(CExitDlg) == 0x7c);
