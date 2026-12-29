#pragma once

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
    void ArmDismissTimer(uint delayMs);
    bool CAdvertising_Dismiss();
    virtual void OnTimer(uint index);
    virtual void OnMouseDown(const int* point, ushort buttons);
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    CAdvertising();
    virtual ClassRegEntry* GetObjectClassTable();
    void LoadSplashImage(uint imageId, uint delayMs);

    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CAdvertising) == 0x90);
