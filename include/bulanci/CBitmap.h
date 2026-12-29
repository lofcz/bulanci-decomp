#pragma once

#include "CGameView.h"
#include "IDSBitmap.h"

class CBitmap : public CGameView, public IDSBitmap {
    static CDSInterfaceLink bitmapLink;

protected:
    CBitmap();

public:
    enum { ClassId = 0x800 };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();
    virtual void Render();
    CBitmap(int x, int y, CDSImage::Raster* source);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
};
C_ASSERT(sizeof(CBitmap) == 0x98);
