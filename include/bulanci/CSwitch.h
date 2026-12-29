#ifndef _C_SWITCH
#define _C_SWITCH

#include "CDSBitmap.h"
#include "CDSVideoPlayer.h"

class CSwitch : public CDSBitmap {
    uchar group;
    CDSVideoPlayer player;
    uchar pressed;
    ushort command;

public:
	// !DECL 0x00423950 BEGIN
	/* 423950 */ void CSwitch_dtor(uchar param_1);
	// !DECL 0x00423950 END
	// !DECL 0x004239e0 BEGIN
	/* 4239E0 */ uchar* CSwitch_GetClassTable();
	// !DECL 0x004239e0 END
	// !DECL 0x004239f0 BEGIN
	/* 4239F0 */ void CSwitch_OnFocusChange(uint source, ushort action);
	// !DECL 0x004239f0 END
	// !DECL 0x00423ad0 BEGIN
	/* 423AD0 */ uchar CSwitch_ScalarDeletingDtor_thunk_Sub68(uchar param_1);
	// !DECL 0x00423ad0 END
	// !DECL 0x00423ae0 BEGIN
	/* 423AE0 */ uchar CSwitch_ScalarDeletingDtor_thunk_Sub10(uchar param_1);
	// !DECL 0x00423ae0 END
	// !DECL 0x00423af0 BEGIN
	/* 423AF0 */ uchar CSwitch_ScalarDeletingDtor_thunk_Sub18(uchar param_1);
	// !DECL 0x00423af0 END
	// !DECL 0x00423b00 BEGIN
	/* 423B00 */ uchar CSwitch_ScalarDeletingDtor_thunk_Sub4(uchar param_1);
	// !DECL 0x00423b00 END
	// !DECL 0x00423b30 BEGIN
	/* 423B30 */ void* CSwitch_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x00423b30 END
	// !DECL 0x00423ef0 BEGIN
	/* 423EF0 */ void CSwitch_PlayIdleTrack();
	// !DECL 0x00423ef0 END
	// !DECL 0x00423f20 BEGIN
	/* 423F20 */ void PlayHoverTrack();
	// !DECL 0x00423f20 END
	// !DECL 0x004244a0 BEGIN
	/* 4244A0 */ uchar CSwitch_DefaultCtor(uchar param_1, uint param_2);
	// !DECL 0x004244a0 END
	// !DECL 0x00424cf0 BEGIN
	/* 424CF0 */ virtual void OnMouseEnter(const int* point);
	// !DECL 0x00424cf0 END
	// !DECL 0x00424d10 BEGIN
	/* 424D10 */ virtual void OnMouseLeave(const int* point);
	// !DECL 0x00424d10 END
	// !DECL 0x00424dc0 BEGIN
	/* 424DC0 */ virtual void OnEvent(ushort message, uint first, uint second);
	// !DECL 0x00424dc0 END
	// !DECL 0x00424e10 BEGIN
	/* 424E10 */ void CSwitch_OnAnimEnd(uint param_1, short param_2);
	// !DECL 0x00424e10 END
	// !DECL 0x00425260 BEGIN
	/* 425260 */ uchar CSwitch_OnMouseClick(uint param_1, uchar param_2);
	// !DECL 0x00425260 END

	// !DECL 0x00424bc0 BEGIN
	/* 424BC0 */ void* CSwitch_ctor(int param_1, int param_2, uchar param_3, ushort param_4);
	// !DECL 0x00424bc0 END
};

#endif
