#ifndef _C_GAME_VIEW
#define _C_GAME_VIEW

#include "CDSView.h"

class CGameView : public CDSView {
    friend class CGaming;
protected:
    uchar state68;
    uchar active;
    uchar state6A;
    uchar state6B;
    int depthOffset;
    uchar slot;
    uchar unknown71[3];
    RECT collision;
    CGaming* gaming;
public:
	// !DECL 0x00416f30 BEGIN
	/* 416F30 */ uchar* CGameView_GetClassTable();
	// !DECL 0x00416f30 END
	// !DECL 0x00417210 BEGIN
	/* 417210 */ virtual RECT* GetWorldCollisionRect(RECT* result) const;
	// !DECL 0x00417210 END
	// !DECL 0x00416f50 BEGIN
	/* 416F50 */ virtual int GetSpatialBucketKey() const;
	// !DECL 0x00416f50 END
	// !DECL 0x00418290 BEGIN
	/* 418290 */ uchar CLevelScript_FireOnSlotPlaced_FromView(uchar param_1, uchar param_2, uchar param_3);
	// !DECL 0x00418290 END
	// !DECL 0x004182d0 BEGIN
	/* 4182D0 */ uchar CGameView_FireOnSlotDisplaced(uchar param_1, uchar param_2);
	// !DECL 0x004182d0 END
	// !DECL 0x00418c60 BEGIN
	/* 418C60 */ void* CGameView_CreateObject();
	// !DECL 0x00418c60 END
	// !DECL 0x00419010 BEGIN
	/* 419010 */ void CGameView_Update(int* param_1);
	// !DECL 0x00419010 END
	// !DECL 0x004191a0 BEGIN
	/* 4191A0 */ void* CGameView_ctor(int param_1, int param_2, int* param_3);
	// !DECL 0x004191a0 END
	// !DECL 0x0041acf0 BEGIN
	/* 41ACF0 */ void CGameView_OnEvent(short param_1, uint param_2, uint* param_3);
	// !DECL 0x0041acf0 END

	// !DECL 0x00416590 BEGIN
	/* 416590 */ void CGameView_InitGamingFields();
	// !DECL 0x00416590 END
	// !DECL 0x00419070 BEGIN
	/* 419070 */ CAnim* CBitmap_ViewHeader_Init(CAnim* param_1);
	// !DECL 0x00419070 END
	// !DECL 0x00419130 BEGIN
	/* 419130 */ void CBitmap_OnDraw();
	// !DECL 0x00419130 END
	// !DECL 0x00419280 BEGIN
	/* 419280 */ void CBitmap_FireOnBitmapEvtFromView(uint param_1, ushort param_2);
	// !DECL 0x00419280 END
	// !DECL 0x0042c160 BEGIN
	/* 42C160 */ uchar CGameView_InsertBeforeSiblingAnchor(void* param_1);
	// !DECL 0x0042c160 END
	// !DECL 0x0042c190 BEGIN
	/* 42C190 */ uchar CGameView_RemoveFromSiblingAnchor(int param_1);
	// !DECL 0x0042c190 END
};
STATIC_ASSERT(sizeof(CGameView) == 0x88);

#endif
