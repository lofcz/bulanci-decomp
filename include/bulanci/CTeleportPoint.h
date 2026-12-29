#ifndef BULANCI_CTELEPORTPOINT_H
#define BULANCI_CTELEPORTPOINT_H

#include "CAnim.h"

class CTeleportPoint : public CAnim {
    friend class CGaming;
    CBulanek* target;
    bool centerOnTarget;

public:
    enum { ClassId = 0x811 };

    // !DECL 0x0041a920 BEGIN
    CTeleportPoint();
    // !DECL 0x0041a920 END
    // !DECL 0x0041a970 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0041a970 END
    // !DECL 0x0041bd20 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0041bd20 END
    // !DECL 0x0041c9a0 BEGIN
    CTeleportPoint(CBulanek* actor, CGaming* gaming, bool center);
    // !DECL 0x0041c9a0 END
    // !DECL 0x0041fed0 BEGIN
    virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
    // !DECL 0x0041fed0 END
};
STATIC_ASSERT(sizeof(CTeleportPoint) == 0xf8);

#endif
