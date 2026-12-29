#pragma once

#include "CAnim.h"

class CExplosion : public CAnim {
    uchar ownerSlot;
public:
    enum { ClassId = 0x817 };
    static ClassRegEntry classInfo;

    CExplosion();
    virtual ClassRegEntry* GetObjectClassTable();
    bool DamageAtPoint(const CDSRect& area, CGameView* entities[], int count, bool closeRange, int direction);
    static void* CreateObject();
    CExplosion(const RECT* source, uchar owner);
    void ApplyAreaDamage();
    virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
};

STATIC_ASSERT(sizeof(CExplosion) == 0xf4);
