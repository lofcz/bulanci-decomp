#ifndef _C_D_S_BMP_IMAGE
#define _C_D_S_BMP_IMAGE

#include <globals.h>

class CDSBmpImage {
public:
	struct RowScratch {
		uchar* data;
		// !DECL 0x00425130 BEGIN
		/* 425130 */ void Allocate(size_t size);
		// !DECL 0x00425130 END
	};

	~CDSBmpImage();
	// !DECL 0x00432290 BEGIN
	/* 432290 */ uchar* CDSBmpImage_GetClassData();
	// !DECL 0x00432290 END
	// !DECL 0x004322a0 BEGIN
	/* 4322A0 */ uchar CDSBmpImage_scalar_deleting_dtor_thunk_n0x4c(uchar param_1);
	// !DECL 0x004322a0 END
	// !DECL 0x004322b0 BEGIN
	/* 4322B0 */ uchar CDSBmpImage_scalar_deleting_dtor_thunk_n0x54(uchar param_1);
	// !DECL 0x004322b0 END
	// !DECL 0x004322c0 BEGIN
	/* 4322C0 */ uchar CDSBmpImage_scalar_deleting_dtor_thunk_n0x58(uchar param_1);
	// !DECL 0x004322c0 END
	// !DECL 0x004322e0 BEGIN
	/* 4322E0 */ uchar CDSBmpImage_scalar_deleting_dtor_thunk_n0x4(uchar param_1);
	// !DECL 0x004322e0 END
	// !DECL 0x00432330 BEGIN
	/* 432330 */ void* CDSBmpImage_ctor(int* param_1, int param_2, char param_3);
	// !DECL 0x00432330 END
	// !DECL 0x00432700 BEGIN
	/* 432700 */ CDSBmpImage* Destroy(uint flags);
	// !DECL 0x00432700 END
};

#endif
