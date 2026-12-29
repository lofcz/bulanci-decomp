#ifndef BULANCI_CEXITDLG_H
#define BULANCI_CEXITDLG_H

#include "CWindow.h"

class CAnim;

class CExitDlg : public CWindow {
    enum { UpperAnimation = 0x10131, LowerAnimation = 0x10132 };

    CAnim* animation;
    uint reserved[2];

public:
    enum { ClassId = 0x806 };

    // !DECL 0x004120f0 BEGIN
    static void* CreateObject();
    // !DECL 0x004120f0 END
    // !DECL 0x0040b290 BEGIN
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    // !DECL 0x0040b290 END
    // !DECL 0x00411b50 BEGIN
    CExitDlg();
    // !DECL 0x00411b50 END
    // !DECL 0x00411de0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00411de0 END
};
STATIC_ASSERT(sizeof(CExitDlg) == 0x7c);

#endif
