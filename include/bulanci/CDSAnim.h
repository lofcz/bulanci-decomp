#pragma once

#include "IDSAnim.h"
#include "CControls.h"

class CDSAnim : public CDSBitmap, public IDSAnim {
    static CDSInterfaceLink animLink;

public:
    DS_DECLARE_CLASS(CDSAnim);

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual void OnShow(bool shown);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
    CDSAnim();
    CDSAnim(int x, int y, IDSVideoSource* source, int flags);
};

C_ASSERT(sizeof(CDSAnim) == 0xd0);
