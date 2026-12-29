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
	/* 423950 */ virtual ~CSwitch();
	// !DECL 0x00423950 END
	// !DECL 0x004239e0 BEGIN
	/* 4239E0 */ virtual char** GetObjectClassTable();
	// !DECL 0x004239e0 END
	// !DECL 0x004239f0 BEGIN
	/* 4239F0 */ virtual void OnMouseDown(const int* point, ushort buttons);
	// !DECL 0x004239f0 END
	// !DECL 0x00423ad0 BEGIN
	// !DECL 0x00423ad0 END
	// !DECL 0x00423ae0 BEGIN
	// !DECL 0x00423ae0 END
	// !DECL 0x00423af0 BEGIN
	// !DECL 0x00423af0 END
	// !DECL 0x00423b00 BEGIN
	// !DECL 0x00423b00 END
	// !DECL 0x00423b30 BEGIN
	// !DECL 0x00423b30 END
	// !DECL 0x00423ef0 BEGIN
	/* 423EF0 */ void CSwitch_PlayIdleTrack();
	// !DECL 0x00423ef0 END
	// !DECL 0x00423f20 BEGIN
	/* 423F20 */ void PlayHoverTrack();
	// !DECL 0x00423f20 END
	// !DECL 0x004244a0 BEGIN
	/* 4244A0 */ CSwitch();
	// !DECL 0x004244a0 END
	// !DECL 0x00424cf0 BEGIN
	/* 424CF0 */ virtual void OnMouseEnter(const int* point);
	// !DECL 0x00424cf0 END
	// !DECL 0x00424d10 BEGIN
	/* 424D10 */ virtual void OnMouseLeave(const int* point);
	// !DECL 0x00424d10 END
	// !DECL 0x00424d30 BEGIN
	/* 424D30 */ void Click();
	// !DECL 0x00424d30 END
	// !DECL 0x00424dc0 BEGIN
	/* 424DC0 */ virtual void OnEvent(ushort message, uint first, uint second);
	// !DECL 0x00424dc0 END
	// !DECL 0x00424e10 BEGIN
	/* 424E10 */ virtual void OnFrameTime(CDSImage::Raster* image, uint time);
	// !DECL 0x00424e10 END
	// !DECL 0x00425160 BEGIN
	/* 425160 */ static void* __cdecl CreateObject();
	// !DECL 0x00425160 END
	// !DECL 0x00425260 BEGIN
	/* 425260 */ virtual void OnMouseUp(const int* point, ushort buttons);
	// !DECL 0x00425260 END

	// !DECL 0x00424bc0 BEGIN
	/* 424BC0 */ void* CSwitch_ctor(int param_1, int param_2, uchar param_3, ushort param_4);
	// !DECL 0x00424bc0 END
};

STATIC_ASSERT(sizeof(CSwitch) == 0xc8);

#endif
