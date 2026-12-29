#pragma once

#include "CAnim.h"

class CTeleportPoint : public CAnim {
    friend class CGaming;
    CBulanek* target;
    bool centerOnTarget;
public:
    enum { ClassId = 0x811 };
    static ClassRegEntry classInfo;

    CTeleportPoint();
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();
    CTeleportPoint(CBulanek* actor, CGaming* gaming, bool center);
    virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
};
STATIC_ASSERT(sizeof(CTeleportPoint) == 0xf8);
