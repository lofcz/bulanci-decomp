#pragma once

#include "CWindow.h"
#include "IDSUpdated.h"

class CAdvertising : public CWindow, public IDSUpdated {
    static CDSInterfaceLink updatedLink;

    enum { DismissTimer = 0 };
    uint reserved;
    bool dismissBlocked;

public:
    DS_DECLARE_CLASS(0x814);

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    void ArmDismissTimer(uint delayMs);
    bool Dismiss();
    virtual void OnTimer(uint index);
    virtual void OnMouseDown(const IDSImage::Point* point, ushort buttons);
    virtual bool OnKeyDown(uchar key, bool systemKey);
    CAdvertising();
    virtual ClassRegEntry* GetObjectClassTable();
    void LoadSplashImage(uint imageId, uint delayMs);
};
C_ASSERT(sizeof(CAdvertising) == 0x90);
