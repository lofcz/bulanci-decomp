#ifndef BULANCI_CEXPLOSION_H
#define BULANCI_CEXPLOSION_H

#include "CAnim.h"

class CExplosion : public CAnim {
    uchar ownerSlot;

public:
    enum { ClassId = 0x817 };

    // !DECL 0x0041aad0 BEGIN
    CExplosion();
    // !DECL 0x0041aad0 END
    // !DECL 0x0041ab20 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0041ab20 END
    // !DECL 0x0041b250 BEGIN
    bool DamageAtPoint(const CDSRect& area, CGameView* entities[], int count, bool closeRange, int direction);
    // !DECL 0x0041b250 END
    // !DECL 0x0041be00 BEGIN
    static void* CreateObject();
    // !DECL 0x0041be00 END
    // !DECL 0x0041ce30 BEGIN
    CExplosion(const RECT* source, uchar owner);
    // !DECL 0x0041ce30 END
    // !DECL 0x0041e140 BEGIN
    void ApplyAreaDamage();
    // !DECL 0x0041e140 END
    // !DECL 0x0041efe0 BEGIN
    virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
    // !DECL 0x0041efe0 END
};

STATIC_ASSERT(sizeof(CExplosion) == 0xf4);

#endif
