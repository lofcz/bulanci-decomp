#pragma once

#include "IDSBitmap.h"
#include "CDSView.h"

class CDSBitmap : public CDSView, public IDSBitmap {
    static CDSInterfaceLink bitmapLink;

protected:
    CDSBitmap();

public:
    enum { ClassId = 0x32 };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual void Render();
    virtual ClassRegEntry* GetObjectClassTable();
    CDSBitmap(int x, int y, CDSImage::Raster* source);
    static void* __cdecl CreateObject();
};
C_ASSERT(sizeof(CDSBitmap) == 0x78);
