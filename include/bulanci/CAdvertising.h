#ifndef BULANCI_CADVERTISING_H
#define BULANCI_CADVERTISING_H

#include "CWindow.h"
#include "CDSUpdatedItem.h"

struct CDSInterfaceLink;

class CAdvertising : public CWindow, public IDSUpdated {
    static ClassRegEntry registration;
    static CDSInterfaceLink updatedLink;

    enum { DismissTimer = 0 };
    uint reserved;
    bool dismissBlocked;

public:
    enum { ClassId = 0x814 };

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    // !DECL 0x0040aca0 BEGIN
    void ArmDismissTimer(uint delayMs);
    // !DECL 0x0040aca0 END
    // !DECL 0x0040acc0 BEGIN
    bool CAdvertising_Dismiss();
    // !DECL 0x0040acc0 END
    // !DECL 0x0040b4b0 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x0040b4b0 END
    // !DECL 0x0040b4d0 BEGIN
    virtual void OnMouseDown(const int* point, ushort buttons);
    // !DECL 0x0040b4d0 END
    // !DECL 0x0040b500 BEGIN
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    // !DECL 0x0040b500 END
    // !DECL 0x0040e5f0 BEGIN
    CAdvertising();
    // !DECL 0x0040e5f0 END
    // !DECL 0x0040e710 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040e710 END
    // !DECL 0x0040e720 BEGIN
    // !DECL 0x0040e720 END
    // !DECL 0x0040e730 BEGIN
    // !DECL 0x0040e730 END
    // !DECL 0x0040e740 BEGIN
    // !DECL 0x0040e740 END
    // !DECL 0x0040e750 BEGIN
    // !DECL 0x0040e750 END
    // !DECL 0x0040fb70 BEGIN
    // !DECL 0x0040fb70 END
    // !DECL 0x0040fe30 BEGIN
    void LoadSplashImage(uint imageId, uint delayMs);
    // !DECL 0x0040fe30 END

    // !DECL 0x00401a10 BEGIN
    // !DECL 0x00401a10 END
    // !DECL 0x0040f250 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0040f250 END
};
STATIC_ASSERT(sizeof(CAdvertising) == 0x90);

#endif
