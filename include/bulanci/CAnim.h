#pragma once

#include "CBitmap.h"
#include "IDSAnim.h"

class CAnim : public CBitmap, public IDSAnim {
    static CDSInterfaceLink animLink;

public:
    DS_DECLARE_CLASS(CAnim);

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }

    virtual void OnShow(bool shown);

    CAnim();
    CAnim(int x, int y, IDSVideoSource* source, int flags);
    virtual void QueuePlayback(CDynPtrArray* entries);
};

C_ASSERT(sizeof(CAnim) == 0xf0);
