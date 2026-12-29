#ifndef _C_TELEPORT_POINT
#define _C_TELEPORT_POINT

#include "CAnim.h"

class CTeleportPoint : public CAnim {
    CBulanek* target;
    bool centerOnTarget;

public:
	// !DECL 0x0041a920 BEGIN
	/* 41A920 */ CTeleportPoint();
	// !DECL 0x0041a920 END
	// !DECL 0x0041a970 BEGIN
	/* 41A970 */ virtual char** GetObjectClassTable();
	// !DECL 0x0041a970 END
	// !DECL 0x0041bd20 BEGIN
	/* 41BD20 */ static void* __cdecl CreateObject();
	// !DECL 0x0041bd20 END
	// !DECL 0x0041c9a0 BEGIN
	/* 41C9A0 */ void* CTeleportPoint_Ctor(void* param_1, uchar param_2, uchar param_3);
	// !DECL 0x0041c9a0 END
	// !DECL 0x0041fca0 BEGIN
	/* 41FCA0 */ void TriggerTeleportFX(void* param_1);
	// !DECL 0x0041fca0 END
	// !DECL 0x0041fed0 BEGIN
	/* 41FED0 */ uchar CTeleportPoint_OnEvent(uint param_1, short param_2);
	// !DECL 0x0041fed0 END
};
STATIC_ASSERT(sizeof(CTeleportPoint) == 0xf8);

#endif
