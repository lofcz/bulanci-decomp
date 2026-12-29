#pragma once

#include "CAnim.h"

class CBulanek;
class CGaming;

class CTeleportPoint : public CAnim {
    CBulanek* target;
    bool centerOnTarget;

public:
    DS_DECLARE_CLASS(CTeleportPoint);

    bool Targets(const CBulanek* actor) const { return target == actor; }
    CTeleportPoint();
    CTeleportPoint(CBulanek* actor, CGaming* gaming, bool center);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
};
C_ASSERT(sizeof(CTeleportPoint) == 0xf8);
