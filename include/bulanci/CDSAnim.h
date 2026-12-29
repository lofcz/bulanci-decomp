#pragma once

#include "IDSAnim.h"
#include "CControls.h"

class CDSAnim : public CDSBitmap, public IDSAnim {
    static CDSInterfaceLink animLink;

public:
    enum { ClassId = 0x33 };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual void OnShow(bool shown);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
    static void* CreateObject();
    CDSAnim();
    virtual ClassRegEntry* GetObjectClassTable();
    CDSAnim(int x, int y, IDSVideoSource* source, int flags);
};

C_ASSERT(sizeof(CDSAnim) == 0xd0);
