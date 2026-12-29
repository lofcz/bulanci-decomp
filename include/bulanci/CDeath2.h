#ifndef BULANCI_CDEATH2_H
#define BULANCI_CDEATH2_H

#include "CAnim.h"

class CDeath2 : public CAnim {
    CBulanek* actor;
    CDSImage::Point origin;

public:
    enum { ClassId = 0x81e };

    virtual void QueuePlayback(void* entries);
    // !DECL 0x00417af0 BEGIN
    virtual void OnRegions(CDSImage::Raster* image, int count, const CDSImage::Region* regions);
    // !DECL 0x00417af0 END
    // !DECL 0x00417b10 BEGIN
    virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
    // !DECL 0x00417b10 END
    // !DECL 0x00419b00 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00419b00 END
    // !DECL 0x0041a8c0 BEGIN
    CDeath2();
    // !DECL 0x0041a8c0 END

    // !DECL 0x00419aa0 BEGIN
    CDeath2(CBulanek* actor, CGaming* arena);
    // !DECL 0x00419aa0 END
    // !DECL 0x0041bcb0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0041bcb0 END
    // !DECL 0x0041c860 BEGIN
    void BindAnimation();
    // !DECL 0x0041c860 END
};
STATIC_ASSERT(sizeof(CDeath2) == 0xfc);

#endif
