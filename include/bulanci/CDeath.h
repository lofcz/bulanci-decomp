#ifndef BULANCI_CDEATH_H
#define BULANCI_CDEATH_H

#include "CAnim.h"

class CDeath : public CAnim {
    CBulanek* actor;
    int hitDirection;
    int collisionEndFrame;
    bool blastDeath;
    CDSImage::Point origin;

public:
    enum { ClassId = 0x7f3 };
    enum { DirectionMask = 3, Blast = 0x80 };

    // !DECL 0x0041b1c0 BEGIN
    virtual void QueuePlayback(void* entries);
    // !DECL 0x0041b1c0 END
    // !DECL 0x00417a40 BEGIN
    virtual void OnDirty(CDSImage::Raster* image, const RECT* areas, uint count);
    // !DECL 0x00417a40 END
    // !DECL 0x00417a70 BEGIN
    virtual void OnRegions(CDSImage::Raster* image, int count, const CDSImage::Region* regions);
    // !DECL 0x00417a70 END
    // !DECL 0x00417a90 BEGIN
    virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
    // !DECL 0x00417a90 END
    // !DECL 0x00419a80 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00419a80 END
    // !DECL 0x0041a860 BEGIN
    CDeath();
    // !DECL 0x0041a860 END

    // !DECL 0x00419a00 BEGIN
    CDeath(CBulanek* actor, CGaming* arena, uint flags);
    // !DECL 0x00419a00 END
    // !DECL 0x0041bc40 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0041bc40 END
    // !DECL 0x0041c610 BEGIN
    void BindAnimation();
    // !DECL 0x0041c610 END
};
STATIC_ASSERT(sizeof(CDeath) == 0x108);

#endif
