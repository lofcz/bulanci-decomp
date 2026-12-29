#pragma once

#include "CGameView.h"
#include "IDSBitmap.h"

class CBitmap : public CGameView, public IDSBitmap {
    static CDSInterfaceLink bitmapLink;

protected:
    CBitmap();

public:
    DS_DECLARE_CLASS(0x800);

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void Render();
    CBitmap(int x, int y, CDSImage::Raster* source);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
};
C_ASSERT(sizeof(CBitmap) == 0x98);
