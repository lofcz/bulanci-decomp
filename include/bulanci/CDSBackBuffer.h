#pragma once

#include <globals.h>
#include "CDSObject.h"
#include "CDSImage.h"

STATIC_ASSERT(sizeof(DDSURFACEDESC) == 0x6c);

class CDSBackBuffer : public CDSObject, public IDSImage {
    static CDSInterfaceLink imageLink;

    IDirectDrawSurface* surface;
public:
    enum { ClassId = 0x19 };
    static ClassRegEntry classInfo;

    static void* CreateObject();
    CDSBackBuffer() : surface(0) {}
    IDirectDrawSurface* GetSurface() const { return surface; }
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    uchar RestoreSurface();
    uchar LockSurface();
    uchar UnlockSurface();
    void ReleaseSurface();
    void RebuildSurface();
    virtual ClassRegEntry* GetObjectClassTable();

    virtual ~CDSBackBuffer();
};
STATIC_ASSERT(sizeof(CDSBackBuffer) == 0x50);
