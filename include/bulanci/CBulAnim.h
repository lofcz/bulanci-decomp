#ifndef _C_BUL_ANIM
#define _C_BUL_ANIM

#include <globals.h>

#include "CDSAnim.h"
class CBulAnim : public CDSAnim {
    uchar team;
public:
    CBulAnim() {}
    CBulAnim(int x, int y, uchar slot) : CDSAnim(x, y, 0, 0), team(slot) {
        EnableEvents(0x200);
    }

	// !DECL 0x0040afd0 BEGIN
	/* 40AFD0 */ void ApplyTeamPalette(uchar color);
	// !DECL 0x0040afd0 END
	// !DECL 0x0040b020 BEGIN
	/* 40B020 */ void OnEvent(ushort message, uint first, uint second);
	// !DECL 0x0040b020 END
	// !DECL 0x0040b850 BEGIN
	/* 40B850 */ virtual void OnShow(uchar shown);
	// !DECL 0x0040b850 END
	// !DECL 0x0040b870 BEGIN
	/* 40B870 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040b870 END
	// !DECL 0x0040eaa0 BEGIN
	/* 40EAA0 */ static void* __cdecl Create();
	// !DECL 0x0040eaa0 END
};
STATIC_ASSERT(sizeof(CBulAnim) == 0xd4);

#endif
