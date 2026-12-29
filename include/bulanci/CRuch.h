#pragma once

#include "CControls.h"

class CRuch : public CDSView, public IDSUpdated {
    static CDSInterfaceLink updatedLink;

public:
    enum { ClassId = 0x7d2 };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    CRuch();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void OnTimer(uint index);
    virtual void Render();
    void SetEnabled(bool enabled);
    static void* CreateObject();
};

STATIC_ASSERT(sizeof(CRuch) == 0x80);
