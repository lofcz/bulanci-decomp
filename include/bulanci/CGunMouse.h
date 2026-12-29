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
	~CDSPointArray() { Resize(0); }

private:
	CDSPointArray(const CDSPointArray&);
	CDSPointArray& operator=(const CDSPointArray&);
};

struct CGunMouseCoordQueue : CDSPointArray {
	int count;
	int head;

	CGunMouseCoordQueue() : count(0), head(0) {}
	// !DECL 0x00425450 BEGIN
	/* 425450 */ // Implicit queue destructor inlines the base destructor.
	// !DECL 0x00425450 END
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
	enum { TrailLength = 30, SamplePeriodMs = 10 };
	CDSImage savedRow;
	CDSImage savedColumn;
	CDSImage savedDot;
	CDSImage savedCrosshair;
	CDSImage::Point cursor;
	CDSImage::Point delayed;
	CDSImage::Point offset;
	CDSImage::Point pendingOffset;
	CDSVideoPlayer player;
	uint lastTick;
	CDSImage::RasterRef dotAnimation;
	CDSImage::RasterRef crosshair;
	bool hasPendingMove;
	bool active;
	bool dotReady;
	CGunMouseCoordQueue queue;

public:
	virtual void OnDirty(IDSImage*, const RECT*, uint) {}
	virtual void OnTrackSwitch(IDSImage*, IDSImage*) {}
	// !DECL 0x00423900 BEGIN
	/* 423900 */ virtual void OnMove(CDSImage::Raster* image, const CDSImage::Point* delta);
	// !DECL 0x00423900 END
	// !DECL 0x00423bd0 BEGIN
	/* 423BD0 */ virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
	// !DECL 0x00423bd0 END
	// !DECL 0x004238e0 BEGIN
	/* 4238E0 */ virtual void Deactivate();
	// !DECL 0x004238e0 END
	// !DECL 0x00423b50 BEGIN
	/* 423B50 */ virtual void Activate();
	// !DECL 0x00423b50 END
	// !DECL 0x00424610 BEGIN
	/* 424610 */ virtual void Draw();
	// !DECL 0x00424610 END
	// !DECL 0x004249b0 BEGIN
	/* 4249B0 */ virtual void Erase();
	// !DECL 0x004249b0 END
	// !DECL 0x00425730 BEGIN
	/* 425730 */ virtual ~CGunMouse();
	// !DECL 0x00425730 END
	// !DECL 0x00425850 BEGIN
	/* 425850 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00425850 END
	// !DECL 0x00425860 BEGIN
	// Compiler-generated deleting destructor for IDSReferenced.
	// !DECL 0x00425860 END
	// !DECL 0x00426060 BEGIN
	/* 426060 */ CGunMouse();
	// !DECL 0x00426060 END
	// !DECL 0x004262a0 BEGIN
	// Compiler-generated scalar deleting destructor.
	// !DECL 0x004262a0 END
	// !DECL 0x00426500 BEGIN
	/* 426500 */ static void* __cdecl CreateObject();
	// !DECL 0x00426500 END

};
STATIC_ASSERT(sizeof(CGunMouse) == 0x218);

#endif
