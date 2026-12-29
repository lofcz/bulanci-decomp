#ifndef _C_D_S_BITMAP
#define _C_D_S_BITMAP

#include "CDSImage.h"
#include "CDSView.h"

class IDSBitmap {
    friend class CMenu;
protected:
    const void* imageVtable;
    const void* subscriberVtable;
    CDSView* imageOwner;
    CDSImage::Raster* image;
public:
	// !DECL 0x00439080 BEGIN
	/* 439080 */ void DrawImage();
	// !DECL 0x00439080 END
};
STATIC_ASSERT(sizeof(IDSBitmap) == 0x10);

class CDSBitmap : public CDSView, public IDSBitmap {
    friend class CMenu;
public:
	// !DECL 0x0040b840 BEGIN
	/* 40B840 */ void Draw();
	// !DECL 0x0040b840 END
	// !DECL 0x00422980 BEGIN
	/* 422980 */ uchar* CDSBitmap_GetClassTable();
	// !DECL 0x00422980 END
	// !DECL 0x00422990 BEGIN
	/* 422990 */ uchar CDSBitmap_AdjustorThunk04_Dtor(uchar param_1);
	// !DECL 0x00422990 END
	// !DECL 0x004274c0 BEGIN
	/* 4274C0 */ uchar CDSBitmap_ScalarDeletingDtor_thunk_Sub18(uchar param_1);
	// !DECL 0x004274c0 END
	// !DECL 0x004274d0 BEGIN
	/* 4274D0 */ uchar CDSBitmap_ScalarDeletingDtor_thunk_Sub68(uchar param_1);
	// !DECL 0x004274d0 END
	// !DECL 0x004274e0 BEGIN
	/* 4274E0 */ uchar CDSBitmap_ScalarDeletingDtor_thunk_Sub10(uchar param_1);
	// !DECL 0x004274e0 END
	// !DECL 0x004274f0 BEGIN
	/* 4274F0 */ void* CDSBitmap_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x004274f0 END
	// !DECL 0x004393d0 BEGIN
	/* 4393D0 */ void* CDSBitmap_ctor(int param_1, int param_2, int* param_3);
	// !DECL 0x004393d0 END
};
STATIC_ASSERT(sizeof(CDSBitmap) == 0x78);

#endif
