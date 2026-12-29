#ifndef _C_D_S_PTR_SLOT_VEC
#define _C_D_S_PTR_SLOT_VEC

#include <globals.h>

class CDSPtrSlotVec {
public:
	void** entries;
	uint count;

	// !DECL 0x00406340 BEGIN
	/* 406340 */ void CDSPtrSlotVec_Resize(int newCount);
	// !DECL 0x00406340 END
};

#endif
