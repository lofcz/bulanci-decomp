#pragma once

#include "CWindow.h"

class CAnim;

class CExitDlg : public CWindow {
    enum { UpperAnimation = 0x10131, LowerAnimation = 0x10132 };

    CAnim* animation;
    uint reserved[2];
public:
    enum { ClassId = 0x806 };

    static void* CreateObject();
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    CExitDlg();
    virtual ClassRegEntry* GetObjectClassTable();
};
STATIC_ASSERT(sizeof(CExitDlg) == 0x7c);
