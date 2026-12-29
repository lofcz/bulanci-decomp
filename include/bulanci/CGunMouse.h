#ifndef _C_GUN_MOUSE
#define _C_GUN_MOUSE

#include <globals.h>

struct CGunMousePoint {
	int x, y;

	CGunMousePoint& operator=(const CGunMousePoint& point) {
		x = point.x;
		y = point.y;
		return *this;
	}
};

struct CGunMouseCoordQueue {
	CGunMousePoint* points;
	int capacity;
	int count;
	int head;

	// !DECL 0x00423ac0 BEGIN
	/* 423AC0 */ void Clear();
	// !DECL 0x00423ac0 END
	// !DECL 0x00424370 BEGIN
	/* 424370 */ bool Push(const CGunMousePoint& point);
	// !DECL 0x00424370 END
	// !DECL 0x004243b0 BEGIN
	/* 4243B0 */ bool Pop(CGunMousePoint& point);
	// !DECL 0x004243b0 END
};

class CGunMouse {
	struct MoveObserver {
		void* vtable;
		// !DECL 0x00423900 BEGIN
		/* 423900 */ void NotifyMove(CDSFlxFile* source, const CGunMousePoint& delta);
		// !DECL 0x00423900 END
		// !DECL 0x00423bd0 BEGIN
		/* 423BD0 */ void OnAnimTick(CDSFlxFile* source, ushort time);
		// !DECL 0x00423bd0 END
	};

	uchar prefix[0x0c];
	MoveObserver observer;
	uchar images[0x180];
	CGunMousePoint cursor;
	CGunMousePoint delayed;
	CGunMousePoint offset;
	CGunMousePoint pendingOffset;
	uchar player[0x48];
	uint lastTick;
	CDSFlxFile* animation;
	void* dotImage;
	bool hasPendingMove;
	bool active;
	bool dotReady;
	CGunMouseCoordQueue queue;

public:
	// !DECL 0x004238e0 BEGIN
	/* 4238E0 */ void CGunMouse_Deactivate();
	// !DECL 0x004238e0 END
	// !DECL 0x00423b50 BEGIN
	/* 423B50 */ void CGunMouse_Activate();
	// !DECL 0x00423b50 END
	// !DECL 0x00424610 BEGIN
	/* 424610 */ void CGunMouse_Draw(void* param_1);
	// !DECL 0x00424610 END
	// !DECL 0x004249b0 BEGIN
	/* 4249B0 */ void CGunMouse_Erase(uchar param_1);
	// !DECL 0x004249b0 END
	// !DECL 0x00425730 BEGIN
	/* 425730 */ void CGunMouse_dtor(uchar param_1);
	// !DECL 0x00425730 END
	// !DECL 0x00425850 BEGIN
	/* 425850 */ uchar* CGunMouse_GetClassTable();
	// !DECL 0x00425850 END
	// !DECL 0x00425860 BEGIN
	/* 425860 */ uchar CGunMouse_ScalarDeletingDtor_thunk(uchar param_1);
	// !DECL 0x00425860 END
	// !DECL 0x004262a0 BEGIN
	/* 4262A0 */ void* CGunMouse_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x004262a0 END

};
STATIC_ASSERT(sizeof(CGunMouse) == 0x218);

#endif
