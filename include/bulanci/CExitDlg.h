#pragma once

#include "CWindow.h"

class CAnim;
class CStaticText;

class CExitDlg : public CWindow {
    enum { PanelLeft = 221, PanelTop = 24 };
    CAnim* animation;
    uint reserved;
    CStaticText* startsLeftLabel;

public:
    enum { ClassId = 0x806 };
    static ClassRegEntry classInfo;

    static void* CreateObject();
    virtual void OnCommand(ushort message, uint first, uint second);
    CExitDlg();
    virtual ClassRegEntry* GetObjectClassTable();
};
C_ASSERT(sizeof(CExitDlg) == 0x7c);
