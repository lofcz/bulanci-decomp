#pragma once

#include "IDSBitmap.h"
#include "CDSView.h"

class CDSBitmap : public CDSView, public IDSBitmap {
    static CDSInterfaceLink bitmapLink;

protected:
    CDSBitmap();

public:
    DS_DECLARE_CLASS(CDSBitmap);

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual void Render();
    CDSBitmap(int x, int y, CDSImage::Raster* source);
};
C_ASSERT(sizeof(CDSBitmap) == 0x78);
