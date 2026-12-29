#pragma once

#include "CBitmap.h"
#include "IDSAnim.h"

class CAnim : public CBitmap, public IDSAnim {
    static CDSInterfaceLink animLink;

public:
    enum { ClassId = 0x7ef };
    static ClassRegEntry classInfo;

    static void* CreateObject();
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }

    virtual void OnShow(bool shown);

    CAnim();
    virtual ClassRegEntry* GetObjectClassTable();
    CAnim(int x, int y, IDSVideoSource* source, int flags);
    virtual void QueuePlayback(CDynPtrArray* entries);
};

C_ASSERT(sizeof(CAnim) == 0xf0);
