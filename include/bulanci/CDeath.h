#ifndef _C_DEATH
#define _C_DEATH

#include <globals.h>

class CDeath {
public:
	// !DECL 0x00416650 BEGIN
	/* 416650 */ void CDeath_UpdateLastManStandingState();
	// !DECL 0x00416650 END
	// !DECL 0x00417a40 BEGIN
	/* 417A40 */ void CDeath_IDSAnim_NotifyEvents(uint param_1, int param_2, int param_3);
	// !DECL 0x00417a40 END
	struct AnimationListener {
		void** vtable;
		// !DECL 0x00417a70 BEGIN
		/* 417A70 */ void UpdateStateFromParams(uint, uint, const int* params);
		// !DECL 0x00417a70 END
	};
	// !DECL 0x00417a90 BEGIN
	/* 417A90 */ void CDeath_OnCorpseHideRequestRespawn(int param_1);
	// !DECL 0x00417a90 END
	// !DECL 0x00419a80 BEGIN
	/* 419A80 */ uchar* CDeath_GetClassTable();
	// !DECL 0x00419a80 END
	// !DECL 0x0041a860 BEGIN
	/* 41A860 */ void CDeath_SubobjectCtor();
	// !DECL 0x0041a860 END

	// !DECL 0x00419a00 BEGIN
	/* 419A00 */ void* CDeath_ctor(CBulanek* param_1, void* param_2, uint param_3);
	// !DECL 0x00419a00 END

	// Partial layout from the vtable installation and state reset in 419A00.
	uchar unknown_00[0x8c];
	AnimationListener animation;
	uchar unknown_90[0x70];
	int state[2];
};

#endif
