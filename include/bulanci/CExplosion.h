#pragma once

#include "CAnim.h"

class CExplosion : public CAnim {
    uchar ownerSlot;

public:
    DS_DECLARE_CLASS(0x817);

    CExplosion();
    virtual ClassRegEntry* GetObjectClassTable();
    bool DamageAtPoint(const CDSRect& probe, CGameView* entities[], int count, bool closeRange, int hitFlags);
    CExplosion(const RECT* source, uchar owner);
    void ApplyAreaDamage();
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
};

C_ASSERT(sizeof(CExplosion) == 0xf4);
