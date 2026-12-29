#ifndef _C_COLOR_SET
#define _C_COLOR_SET

#include "CDSView.h"
class CColorSet : public CDSView {
    uchar colorIndex;
    uchar team;
    CDSImage* image;
    CColorSet();
public:
	// !DECL 0x0040aed0 BEGIN
	/* 40AED0 */ void CColorSet_Render(void* param_1);
	// !DECL 0x0040aed0 END
	// !DECL 0x0040b780 BEGIN
	/* 40B780 */ uchar* CColorSet_GetTypeDescriptor();
	// !DECL 0x0040b780 END
	// !DECL 0x0040b790 BEGIN
	/* 40B790 */ uchar CColorSet_ScalarDeletingDtor_thunk(uchar param_1);
	// !DECL 0x0040b790 END
	// !DECL 0x0040b7a0 BEGIN
	/* 40B7A0 */ uchar CColorSet_ScalarDeletingDtor_thunk_Sub18(uchar param_1);
	// !DECL 0x0040b7a0 END
	// !DECL 0x0040b7b0 BEGIN
	/* 40B7B0 */ uchar CColorSet_ScalarDeletingDtor_thunk_Sub4(uchar param_1);
	// !DECL 0x0040b7b0 END
	// !DECL 0x0040b7c0 BEGIN
	/* 40B7C0 */ void CColorSet_dtor(uchar param_1);
	// !DECL 0x0040b7c0 END
	// !DECL 0x0040cc60 BEGIN
	/* 40CC60 */ void CColorSet_SetColorIndex(uchar index);
	// !DECL 0x0040cc60 END
	// !DECL 0x0040ccc0 BEGIN
	/* 40CCC0 */ void CColorSet_LoadData(const uchar* data);
	// !DECL 0x0040ccc0 END
	// !DECL 0x0040e9f0 BEGIN
	/* 40E9F0 */ static CColorSet* CColorSet_Allocate();
	// !DECL 0x0040e9f0 END
	// !DECL 0x0040ea80 BEGIN
	/* 40EA80 */ void* CColorSet_vDtor(uchar param_1);
	// !DECL 0x0040ea80 END
	// !DECL 0x0040f580 BEGIN
	/* 40F580 */ uchar CColorSet_OnMouseDown(int* param_1);
	// !DECL 0x0040f580 END

	// !DECL 0x0040ffd0 BEGIN
	/* 40FFD0 */ void* CColorSet_ctor_slotPillar(int param_1, int param_2, uchar param_3);
	// !DECL 0x0040ffd0 END
};

#endif
