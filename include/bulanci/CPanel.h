#ifndef _C_PANEL
#define _C_PANEL

#include "CDSView.h"
#include "CDSImage.h"

class CDsString;

class CPanel : public CDSView {
    CGame* game;
    uchar playerCount;
    uchar unknown6D[3];
    CDSImage::RasterRef resources[2];
    CShotCounter* ammoLabels[4];
    CDSBitmap* weaponStrips[4];
    CDSBitmap* eliminatedIndicators[4];
    CNumCounter* scores[4];
    CStaticText* timerLabel;
    CBulPicture* portraits[4];
    CStaticText* names[4];
    CStaticText* statusLabels[4];
    CBlackView* covers[4];
public:
    // !DECL 0x004280f0 BEGIN
    /* 4280F0 */ explicit CPanel(CGame* owner);
    // !DECL 0x004280f0 END
    // !DECL 0x004276c0 BEGIN
    /* 4276C0 */ void UpdatePlayerScore(uchar slot, bool animate);
    // !DECL 0x004276c0 END
    // !DECL 0x00427710 BEGIN
    /* 427710 */ void SetRoundTimerText(const CDsString& text);
    // !DECL 0x00427710 END
	// !DECL 0x00427c90 BEGIN
	/* 427C90 */ void UpdatePlayerAmmoStrip(CBulanek* actor);
	// !DECL 0x00427c90 END
	// !DECL 0x00426ce0 BEGIN
	/* 426CE0 */ void CPanel_OnEvent(short param_1);
	// !DECL 0x00426ce0 END
	// !DECL 0x00427510 BEGIN
	/* 427510 */ CPanel();
	// !DECL 0x00427510 END
	// !DECL 0x00427590 BEGIN
	/* 427590 */ uchar* CPanel_GetTypeDescriptor();
	// !DECL 0x00427590 END
	// !DECL 0x004275a0 BEGIN
	/* 4275A0 */ uchar CPanel_AdjustorThunk04_Dtor(uchar param_1);
	// !DECL 0x004275a0 END
	// !DECL 0x004275b0 BEGIN
	/* 4275B0 */ uchar CPanel_AdjustorThunk10_Dtor(uchar param_1);
	// !DECL 0x004275b0 END
	// !DECL 0x004275c0 BEGIN
	/* 4275C0 */ uchar CPanel_AdjustorThunk18_Dtor(uchar param_1);
	// !DECL 0x004275c0 END
	// !DECL 0x004275d0 BEGIN
	/* 4275D0 */ void CPanel_dtor(uchar param_1);
	// !DECL 0x004275d0 END
	// !DECL 0x00427640 BEGIN
	/* 427640 */ void CPanel_Render(char param_1);
	// !DECL 0x00427640 END
	// !DECL 0x00427c10 BEGIN
	/* 427C10 */ void* CPanel_vDtor(uchar param_1);
	// !DECL 0x00427c10 END
};

STATIC_ASSERT(sizeof(CPanel) == 0xfc);

#endif
