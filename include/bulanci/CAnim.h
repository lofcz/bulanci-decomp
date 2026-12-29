#pragma once

#include "CBitmap.h"
#include "CDSAnim.h"

class CAnim : public CBitmap, public IDSAnim {
    static CDSInterfaceLink animLink;

public:
    enum { ClassId = 0x7ef };
    static ClassRegEntry classInfo;

    static void* CreateObject();
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }

    virtual void OnShow(uchar shown);

    CAnim();
    virtual ClassRegEntry* GetObjectClassTable();
    CAnim(int x, int y, IDSVideoSource* source, int flags);
    virtual void QueuePlayback(CDynPtrArray* entries);
};

STATIC_ASSERT(sizeof(CAnim) == 0xf0);
