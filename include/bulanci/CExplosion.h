#ifndef _C_EXPLOSION
#define _C_EXPLOSION

#include "CAnim.h"

class CExplosion : public CAnim {
	uchar ownerSlot;
public:
	// !DECL 0x0041aad0 BEGIN
	/* 41AAD0 */ CExplosion();
	// !DECL 0x0041aad0 END
	// !DECL 0x0041ab20 BEGIN
	/* 41AB20 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0041ab20 END
	// !DECL 0x0041b250 BEGIN
	/* 41B250 */ bool DamageAtPoint(const CDSRect& area, CGameView* entities[], int count, bool closeRange, int direction);
	// !DECL 0x0041b250 END
	// !DECL 0x0041be00 BEGIN
	/* 41BE00 */ static void* CreateObject();
	// !DECL 0x0041be00 END
	// !DECL 0x0041ce30 BEGIN
	/* 41CE30 */ CExplosion(const RECT* source, uchar owner);
	// !DECL 0x0041ce30 END
	// !DECL 0x0041e140 BEGIN
	/* 41E140 */ void ApplyAreaDamage();
	// !DECL 0x0041e140 END
	// !DECL 0x0041efe0 BEGIN
	/* 41EFE0 */ virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
	// !DECL 0x0041efe0 END
};

STATIC_ASSERT(sizeof(CExplosion) == 0xf4);

#endif
