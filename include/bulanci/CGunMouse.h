#ifndef _C_GUN_MOUSE
#define _C_GUN_MOUSE

#include "CDSMouse.h"
#include "CDSVideoPlayer.h"
#include "ODSImage.h"

struct CDSPointArray {
	CDSImage::Point* points;
	int capacity;

	CDSPointArray() : points(0), capacity(0) {}
	// !DECL 0x00424400 BEGIN
	/* 424400 */ static void Construct(CDSImage::Point* first, int size);
	// !DECL 0x00424400 END
	// !DECL 0x004250c0 BEGIN
	/* 4250C0 */ void Resize(int size);
	// !DECL 0x004250c0 END
	// !DECL 0x00425450 BEGIN
	/* 425450 */ ~CDSPointArray() { Resize(0); }
	// !DECL 0x00425450 END

private:
	CDSPointArray(const CDSPointArray&);
	CDSPointArray& operator=(const CDSPointArray&);
};

struct CGunMouseCoordQueue : CDSPointArray {
	int count;
	int head;

	CGunMouseCoordQueue() : count(0), head(0) {}
	// !DECL 0x00423ac0 BEGIN
	/* 423AC0 */ void Clear();
	// !DECL 0x00423ac0 END
	// !DECL 0x00424370 BEGIN
	/* 424370 */ bool Push(const CDSImage::Point& point);
	// !DECL 0x00424370 END
	// !DECL 0x004243b0 BEGIN
	/* 4243B0 */ bool Pop(CDSImage::Point& point);
	// !DECL 0x004243b0 END
	// !DECL 0x004253d0 BEGIN
	/* 4253D0 */ bool Reserve(int size);
	// !DECL 0x004253d0 END
};

// src: RTTI The image observer at 0x483794 is the second base of CGunMouse.
class CGunMouse : public CDSMouse, public ODSImage {
	CDSImage images[4];
	CDSImage::Point cursor;
	CDSImage::Point delayed;
	CDSImage::Point offset;
	CDSImage::Point pendingOffset;
	CDSVideoPlayer player;
	uint lastTick;
	CDSImage::Raster* animation;
	CDSImage::Raster* dotImage;
	bool hasPendingMove;
	bool active;
	bool dotReady;
	CGunMouseCoordQueue queue;

public:
	// !DECL 0x00423900 BEGIN
	/* 423900 */ virtual void OnMove(CDSImage::Raster* image, const CDSImage::Point* delta);
	// !DECL 0x00423900 END
	// !DECL 0x00423bd0 BEGIN
	/* 423BD0 */ virtual void OnFrameTime(CDSImage::Raster* image, uint time);
	// !DECL 0x00423bd0 END
	// !DECL 0x004238e0 BEGIN
	/* 4238E0 */ void CGunMouse_Deactivate();
	// !DECL 0x004238e0 END
	// !DECL 0x00423b50 BEGIN
	/* 423B50 */ void CGunMouse_Activate();
	// !DECL 0x00423b50 END
	// !DECL 0x00424610 BEGIN
	/* 424610 */ void CGunMouse_Draw(void* target);
	// !DECL 0x00424610 END
	// !DECL 0x004249b0 BEGIN
	/* 4249B0 */ void CGunMouse_Erase(uchar);
	// !DECL 0x004249b0 END
	// !DECL 0x00425730 BEGIN
	/* 425730 */ void CGunMouse_dtor(uchar);
	// !DECL 0x00425730 END
	// !DECL 0x00425850 BEGIN
	/* 425850 */ virtual char** GetObjectClassTable();
	// !DECL 0x00425850 END
	// !DECL 0x00425860 BEGIN
	/* 425860 */ uchar CGunMouse_ScalarDeletingDtor_thunk(uchar flags);
	// !DECL 0x00425860 END
	// !DECL 0x004262a0 BEGIN
	/* 4262A0 */ void* CGunMouse_ScalarDeletingDtor(uchar flags);
	// !DECL 0x004262a0 END

};
STATIC_ASSERT(sizeof(CGunMouse) == 0x218);

#endif
