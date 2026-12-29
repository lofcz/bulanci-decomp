#ifndef _C_DEATH
#define _C_DEATH

#include "CAnim.h"

// src: RTTI 482184, ODSImage vtable 482110.
class CDeath : public CAnim {
	CBulanek* actor;
	int direction;
	int deactivationFrame;
	bool alternate;
	CDSImage::Point origin;
public:
	// !DECL 0x0041b1c0 BEGIN
	/* 41B1C0 */ virtual void QueuePlayback(void* entries);
	// !DECL 0x0041b1c0 END
	// !DECL 0x00417a40 BEGIN
	/* 417A40 */ virtual void OnDirty(CDSImage::Raster* image, const RECT* areas, uint count);
	// !DECL 0x00417a40 END
	// !DECL 0x00417a70 BEGIN
	/* 417A70 */ virtual void OnRegions(CDSImage::Raster* image, int count, const CDSImage::Region* regions);
	// !DECL 0x00417a70 END
	// !DECL 0x00417a90 BEGIN
	/* 417A90 */ virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
	// !DECL 0x00417a90 END
	// !DECL 0x00419a80 BEGIN
	/* 419A80 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00419a80 END
	// !DECL 0x0041a860 BEGIN
	/* 41A860 */ CDeath();
	// !DECL 0x0041a860 END

	// !DECL 0x00419a00 BEGIN
	/* 419A00 */ CDeath(CBulanek* actor, CGaming* arena, uint flags);
	// !DECL 0x00419a00 END
	// !DECL 0x0041bc40 BEGIN
	/* 41BC40 */ static void* __cdecl CreateObject();
	// !DECL 0x0041bc40 END
	// !DECL 0x0041c610 BEGIN
	/* 41C610 */ void BindAnimation();
	// !DECL 0x0041c610 END
};
STATIC_ASSERT(sizeof(CDeath) == 0x108);

#endif
