#pragma once

#include "CAnim.h"

class CBulanek;
class CGaming;

class CTeleportPoint : public CAnim {
    CBulanek* target;
    bool isSource;

public:
    DS_DECLARE_CLASS(CTeleportPoint);
    static const bool Source = true;
    static const bool Destination = false;
    enum { PointsPerPair = 2 };

    bool Targets(const CBulanek* actor) const { return target == actor; }
    CTeleportPoint();
    CTeleportPoint(CBulanek* actor, CGaming* gaming, bool source);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
};
C_ASSERT(sizeof(CTeleportPoint) == 0xf8);
