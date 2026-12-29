#pragma once

#include "CWindow.h"

class CAnim;

class CExitDlg : public CWindow {
    CAnim* animation;
    uint reserved[2];
public:
    enum { ClassId = 0x806 };
    static ClassRegEntry classInfo;

    static void* CreateObject();
    virtual void OnCommand(ushort message, uint first, uint second);
    CExitDlg();
    virtual ClassRegEntry* GetObjectClassTable();
};
STATIC_ASSERT(sizeof(CExitDlg) == 0x7c);
