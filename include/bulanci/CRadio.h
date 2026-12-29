#ifndef _C_RADIO
#define _C_RADIO

#include "CDSView.h"

class CRadio : public CDSView {
    friend class CGameTypeDlg;
    uchar selected;

public:
    uchar GetSelected() const { return selected; }
	// !DECL 0x00403d20 BEGIN
	/* 403D20 */ uchar SetItemDisabled(int param_1, char param_2);
	// !DECL 0x00403d20 END
	// !DECL 0x00402fb0 BEGIN
	/* 402FB0 */ void CRadio_OnMouseDown(uint param_1, short param_2);
	// !DECL 0x00402fb0 END
	// !DECL 0x00403010 BEGIN
	/* 403010 */ uint CRadio_GetDataSize();
	// !DECL 0x00403010 END
	// !DECL 0x00403020 BEGIN
	/* 403020 */ uchar CRadio_Invalidate(int* param_1);
	// !DECL 0x00403020 END
	// !DECL 0x00403ac0 BEGIN
	/* 403AC0 */ void CRadio_Render(void* param_1);
	// !DECL 0x00403ac0 END
	// !DECL 0x00403cc0 BEGIN
	/* 403CC0 */ void CRadio_SetSelected(uchar param_1);
	// !DECL 0x00403cc0 END
	// !DECL 0x00403d10 BEGIN
	/* 403D10 */ uchar CRadio_LoadData(uchar* param_1);
	// !DECL 0x00403d10 END
	// !DECL 0x00405240 BEGIN
	/* 405240 */ uchar CRadio_OnMouseUp(uint param_1, uchar param_2);
	// !DECL 0x00405240 END
	// !DECL 0x00407300 BEGIN
	/* 407300 */ uchar CRadio_ctor(uchar param_1);
	// !DECL 0x00407300 END
	// !DECL 0x004073a0 BEGIN
	/* 4073A0 */ uchar* CRadio_GetTypeDescriptor();
	// !DECL 0x004073a0 END
	// !DECL 0x004073b0 BEGIN
	/* 4073B0 */ uchar CRadio_AdjustorThunk04_Dtor(uchar param_1);
	// !DECL 0x004073b0 END
	// !DECL 0x004073c0 BEGIN
	/* 4073C0 */ uchar CRadio_AdjustorThunk10_Dtor(uchar param_1);
	// !DECL 0x004073c0 END
	// !DECL 0x004073d0 BEGIN
	/* 4073D0 */ uchar CRadio_AdjustorThunk18_Dtor(uchar param_1);
	// !DECL 0x004073d0 END
	// !DECL 0x00407500 BEGIN
	/* 407500 */ void CRadio_dtor(uchar param_1);
	// !DECL 0x00407500 END
	// !DECL 0x00407f30 BEGIN
	/* 407F30 */ void* CRadio_vDtor(uchar param_1);
	// !DECL 0x00407f30 END
	// !DECL 0x00408540 BEGIN
	/* 408540 */ void* CRadio_BuildAt(int param_1, uint param_2);
	// !DECL 0x00408540 END
	// !DECL 0x0040aa00 BEGIN
	/* 40AA00 */ void CRadio_SaveData(uchar* destination);
	// !DECL 0x0040aa00 END

	// !DECL 0x004075f0 BEGIN
	/* 4075F0 */ uchar CRadio_AddOption(int param_1, uint param_2);
	// !DECL 0x004075f0 END

	// !DECL 0x00405280 BEGIN
	/* 405280 */ int CRadio_HitTestRowAtPoint(int* param_1);
	// !DECL 0x00405280 END
};

#endif
