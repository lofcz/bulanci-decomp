#ifndef _C_MINA
#define _C_MINA

#include "CGameView.h"

class CMina : public CGameView {
public:
	// !DECL 0x00416790 BEGIN
	/* 416790 */ uchar CMina_RenderAnimFrame(char param_1);
	// !DECL 0x00416790 END
	// !DECL 0x00419f70 BEGIN
	/* 419F70 */ uchar CMina_CheckTraceAreasForSlot(uint* param_1);
	// !DECL 0x00419f70 END
	// !DECL 0x00419fd0 BEGIN
	/* 419FD0 */ void CMina_UpdateTraceAreas(void* param_1);
	// !DECL 0x00419fd0 END
	// !DECL 0x0041a990 BEGIN
	/* 41A990 */ uchar CMina_DefaultCtor(uchar param_1, uint param_2);
	// !DECL 0x0041a990 END
	// !DECL 0x0041aa30 BEGIN
	/* 41AA30 */ uchar* CMina_GetClassTable();
	// !DECL 0x0041aa30 END
	// !DECL 0x0041aa50 BEGIN
	/* 41AA50 */ uchar CMina_ScalarDeletingDtor_thunk_Subf0(uchar param_1);
	// !DECL 0x0041aa50 END
	// !DECL 0x0041aa60 BEGIN
	/* 41AA60 */ uchar CMina_ScalarDeletingDtor_thunk_Sub18(uchar param_1);
	// !DECL 0x0041aa60 END
	// !DECL 0x0041aa70 BEGIN
	/* 41AA70 */ uchar CMina_ScalarDeletingDtor_thunk_Sub98(uchar param_1);
	// !DECL 0x0041aa70 END
	// !DECL 0x0041aa80 BEGIN
	/* 41AA80 */ uchar CMina_IdentityCast_Subec(int param_1);
	// !DECL 0x0041aa80 END
	// !DECL 0x0041aa90 BEGIN
	/* 41AA90 */ uchar CMina_AdjustOffsetDtor(uchar param_1);
	// !DECL 0x0041aa90 END
	// !DECL 0x0041aaa0 BEGIN
	/* 41AAA0 */ uchar CMina_ReleaseViaVtable_Subf0(int param_1);
	// !DECL 0x0041aaa0 END
	// !DECL 0x0041aab0 BEGIN
	/* 41AAB0 */ uchar CMina_ScalarDeletingDtor_thunk_Sub88(uchar param_1);
	// !DECL 0x0041aab0 END
	// !DECL 0x0041aac0 BEGIN
	/* 41AAC0 */ uchar CMina_ScalarDeletingDtor_thunk_Sub10(uchar param_1);
	// !DECL 0x0041aac0 END
	// !DECL 0x0041b210 BEGIN
	/* 41B210 */ uchar CMina_OnSchedulerHook(void* param_1);
	// !DECL 0x0041b210 END
	// !DECL 0x0041b4a0 BEGIN
	/* 41B4A0 */ uchar CMina_ReleaseDangerZoneNode(void* param_1);
	// !DECL 0x0041b4a0 END
	// !DECL 0x0041c010 BEGIN
	/* 41C010 */ void CMina_dtor(uchar param_1);
	// !DECL 0x0041c010 END
	// !DECL 0x0041c0d0 BEGIN
	/* 41C0D0 */ uchar CMina_RegisterDangerZone(int param_1);
	// !DECL 0x0041c0d0 END
	// !DECL 0x0041c530 BEGIN
	/* 41C530 */ void* CMina_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x0041c530 END
	// !DECL 0x0041cb70 BEGIN
	/* 41CB70 */ uchar CMina_Ctor(uchar param_1);
	// !DECL 0x0041cb70 END
	// !DECL 0x0041cce0 BEGIN
	/* 41CCE0 */ uchar InitMine(int param_1);
	// !DECL 0x0041cce0 END
	// !DECL 0x0041e070 BEGIN
	/* 41E070 */ bool ExplodeMine();
	// !DECL 0x0041e070 END
	// !DECL 0x0041efb0 BEGIN
	/* 41EFB0 */ void OnEvent(ushort message, uint first, uint* second);
	// !DECL 0x0041efb0 END
};

#endif
