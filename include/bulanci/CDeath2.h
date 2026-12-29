#ifndef _C_DEATH2
#define _C_DEATH2

#include "CAnim.h"

// src: RTTI 48228C, ODSImage vtable 482218.
class CDeath2 : public CAnim {
	CBulanek* actor;
	CDSImage::Point origin;
public:
	virtual void QueuePlayback(void* entries);
	// !DECL 0x00417af0 BEGIN
	/* 417AF0 */ virtual void OnRegions(CDSImage::Raster* image, int count, const CDSImage::Region* regions);
	// !DECL 0x00417af0 END
	// !DECL 0x00417b10 BEGIN
	/* 417B10 */ virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
	// !DECL 0x00417b10 END
	// !DECL 0x00419b00 BEGIN
	/* 419B00 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00419b00 END
	// !DECL 0x0041a8c0 BEGIN
	/* 41A8C0 */ CDeath2();
	// !DECL 0x0041a8c0 END

	// !DECL 0x00419aa0 BEGIN
	/* 419AA0 */ CDeath2(CBulanek* actor, CGaming* arena);
	// !DECL 0x00419aa0 END
	// !DECL 0x0041bcb0 BEGIN
	/* 41BCB0 */ static void* __cdecl CreateObject();
	// !DECL 0x0041bcb0 END
	// !DECL 0x0041c860 BEGIN
	/* 41C860 */ void BindAnimation();
	// !DECL 0x0041c860 END
};
STATIC_ASSERT(sizeof(CDeath2) == 0xfc);

#endif
