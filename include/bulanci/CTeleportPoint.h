#pragma once

#include "CAnim.h"

class CBulanek;
class CGaming;

class CTeleportPoint : public CAnim {
    CBulanek* target;
    bool centerOnTarget;
public:
    enum { ClassId = 0x811 };
    static ClassRegEntry classInfo;

    bool Targets(const CBulanek* actor) const { return target == actor; }
    CTeleportPoint();
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();
    CTeleportPoint(CBulanek* actor, CGaming* gaming, bool center);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
};
STATIC_ASSERT(sizeof(CTeleportPoint) == 0xf8);
