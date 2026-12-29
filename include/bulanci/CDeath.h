#pragma once

#include "CAnim.h"

class CBulanek;
class CGaming;

class CDeath : public CAnim {
    CBulanek* actor;
    int hitDirection;
    int collisionEndFrame;
    bool blastDeath;
    CDSImage::Point frameAnchor;

public:
    enum { ClassId = 0x7f3 };
    static ClassRegEntry classInfo;
    enum { Blast = 0x80 };

    virtual void QueuePlayback(CDynPtrArray* entries);
    virtual void OnDirty(CDSImage::Raster* image, const RECT* areas, uint count);
    virtual void OnRegions(CDSImage::Raster* image, int count, const CDSImage::Region* regions);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
    virtual ClassRegEntry* GetObjectClassTable();
    CDeath();

    CDeath(CBulanek* actor, CGaming* arena, uint flags);
    static void* __cdecl CreateObject();
    void BindAnimation();
};
C_ASSERT(sizeof(CDeath) == 0x108);
