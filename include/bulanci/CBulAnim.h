#ifndef _C_BUL_ANIM
#define _C_BUL_ANIM

#include <globals.h>

#include "CDSAnim.h"
class CBulAnim : public CDSAnim {
    uchar team;
public:
	// !DECL 0x0040afd0 BEGIN
	/* 40AFD0 */ void CBulAnim_ApplyTeamPalette(uchar color);
	// !DECL 0x0040afd0 END
	// !DECL 0x0040b020 BEGIN
	/* 40B020 */ void OnEvent(ushort message, uint first, uint second);
	// !DECL 0x0040b020 END
	// !DECL 0x0040b830 BEGIN
	/* 40B830 */ uchar* GetTypeInfo_Sub78();
	// !DECL 0x0040b830 END
	// !DECL 0x0040b850 BEGIN
	/* 40B850 */ virtual void OnShow(uchar shown);
	// !DECL 0x0040b850 END
	// !DECL 0x0040b870 BEGIN
	/* 40B870 */ uchar* PrimaryDtor_thunk();
	// !DECL 0x0040b870 END
	// !DECL 0x0040b880 BEGIN
	/* 40B880 */ uchar Sub78_CDSObjectAdjust_thunk(int param_1);
	// !DECL 0x0040b880 END
	// !DECL 0x0040eaa0 BEGIN
	/* 40EAA0 */ static CDSAnim* CreateCBulAnim();
	// !DECL 0x0040eaa0 END
	// !DECL 0x00439550 BEGIN
	/* 439550 */ uchar Sub78ChainOp_thunk(int param_1);
	// !DECL 0x00439550 END
};
STATIC_ASSERT(sizeof(CBulAnim) == 0xd4);

#endif
