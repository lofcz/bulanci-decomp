#ifndef _C_D_S_PTR_SLOT_VEC
#define _C_D_S_PTR_SLOT_VEC

#include <globals.h>

class CDSPtrSlotVec {
public:
	void** entries;
	uint count;

	CDSPtrSlotVec() : entries(0), count(0) {}
	explicit CDSPtrSlotVec(int capacity) : entries(0), count(0) {
		CDSPtrSlotVec_Resize(capacity);
	}
	~CDSPtrSlotVec() { CDSPtrSlotVec_Resize(0); }

	// !DECL 0x00403240 BEGIN
	/* 403240 */ static void MemMoveDword(void** destination, void* const* source, int length);
	// !DECL 0x00403240 END
	// !DECL 0x00406340 BEGIN
	/* 406340 */ void CDSPtrSlotVec_Resize(int newCount);
	// !DECL 0x00406340 END
	// !DECL 0x00436d20 BEGIN
	/* 436D20 */ void AssignFromDesc(const CDSPtrSlotVec& source);
	// !DECL 0x00436d20 END
};

#endif
