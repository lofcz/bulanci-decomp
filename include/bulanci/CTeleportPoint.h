#pragma once

#include "CAnim.h"

class CBulanek;
class CGaming;

class CTeleportPoint : public CAnim {
    CBulanek* target;
    bool centerOnTarget;

public:
    DS_DECLARE_CLASS(0x811);

    bool Targets(const CBulanek* actor) const { return target == actor; }
    CTeleportPoint();
    virtual ClassRegEntry* GetObjectClassTable();
    CTeleportPoint(CBulanek* actor, CGaming* gaming, bool center);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
};
C_ASSERT(sizeof(CTeleportPoint) == 0xf8);
