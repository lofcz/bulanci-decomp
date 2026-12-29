#pragma once

#include "CAnim.h"

class CBulanek;
class CGaming;

class CDeath2 : public CAnim {
    const CBulanek* actor;
    CDSImage::Point frameAnchor;

public:
    enum { ClassId = 0x81e };
    static ClassRegEntry classInfo;

    virtual void QueuePlayback(CDynPtrArray* entries);
    virtual void OnRegions(CDSImage::Raster* image, int count, const CDSImage::Region* regions);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
    virtual ClassRegEntry* GetObjectClassTable();
    CDeath2();

    CDeath2(CBulanek* actor, CGaming* arena);
    static void* __cdecl CreateObject();
    void BindAnimation();
};
C_ASSERT(sizeof(CDeath2) == 0xfc);
