#ifndef _C_SETUP_DLG
#define _C_SETUP_DLG

#include "CWindow.h"
#include "CVolume.h"

class CSetupDlg : public CWindow {
    enum { Midpoint = 50 };
    CVolume* balanceBar;
    CStaticText* balanceLabel;

public:
    enum { ClassId = 0x80a };
    int GetVolumeBinding() const { return balanceBar->Value(); }

    // !DECL 0x0040e290 BEGIN
    CSetupDlg();
    // !DECL 0x0040e290 END
    // !DECL 0x0040e4d0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040e4d0 END
    // !DECL 0x0040e4e0 BEGIN
    void UpdateVolumeLabel(int balance);
    // !DECL 0x0040e4e0 END
    // !DECL 0x0040e5b0 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x0040e5b0 END

    // !DECL 0x0040e590 BEGIN
    void SetVolumeBinding(int balance);
    // !DECL 0x0040e590 END
    // !DECL 0x0040f1e0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0040f1e0 END
};
STATIC_ASSERT(sizeof(CSetupDlg) == 0x78);

#endif
