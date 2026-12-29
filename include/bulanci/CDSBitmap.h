#pragma once

#include "IDSBitmap.h"
#include "CDSView.h"

class CDSBitmap : public CDSView, public IDSBitmap {
    static CDSInterfaceLink bitmapLink;

protected:
    CDSBitmap();

public:
    DS_DECLARE_CLASS(0x32);

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual void Render();
    virtual ClassRegEntry* GetObjectClassTable();
    CDSBitmap(int x, int y, CDSImage::Raster* source);
};
C_ASSERT(sizeof(CDSBitmap) == 0x78);
