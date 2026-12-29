#ifndef _C_BITMAP
#define _C_BITMAP

#include "CGameView.h"
#include "CDSBitmap.h"

class CBitmap : public CGameView, public IDSBitmap {
protected:
    CBitmap();
    virtual ~CBitmap();
public:
    virtual uchar* GetInterfaceTypeInfo();
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
	// !DECL 0x00418260 BEGIN
	/* 418260 */ uchar CLevelScript_FireOnBitmapEvt_FromView(int param_1, ushort param_2);
	// !DECL 0x00418260 END
	// !DECL 0x00419120 BEGIN
    virtual char** GetObjectClassTable();
    // !DECL 0x00419120 END
	// !DECL 0x00419140 BEGIN
	/* 419140 */ void* CBitmap_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x00419140 END
	// !DECL 0x00419160 BEGIN
	/* 419160 */ uchar CBitmap_AdjustOffsetDtor(uchar param_1);
	// !DECL 0x00419160 END
	// !DECL 0x00419170 BEGIN
	/* 419170 */ uchar CBitmap_ScalarDeletingDtor_thunk_Sub88(uchar param_1);
	// !DECL 0x00419170 END
	// !DECL 0x00419180 BEGIN
	/* 419180 */ uchar CBitmap_ScalarDeletingDtor_thunk_Sub10(uchar param_1);
	// !DECL 0x00419180 END
	// !DECL 0x00419190 BEGIN
	/* 419190 */ uchar CBitmap_ScalarDeletingDtor_thunk_Sub18(uchar param_1);
	// !DECL 0x00419190 END
    // !DECL 0x0041a780 BEGIN
    static CBitmap* CreateObject();
    // !DECL 0x0041a780 END
};
STATIC_ASSERT(sizeof(CBitmap) == 0x98);

#endif
