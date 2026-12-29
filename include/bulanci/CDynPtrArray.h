#ifndef BULANCI_C_DYN_PTR_ARRAY_H
#define BULANCI_C_DYN_PTR_ARRAY_H

#include "CDSPtrSlotVec.h"

// CDSPtrSlotVec::count is the allocated capacity. Only the first size
// entries take part in subscriber walks and element searches.
class CDynPtrArray : public CDSPtrSlotVec {
public:
	int size;
	int growth;

	// !DECL 0x00436f20 BEGIN
	/* 436F20 */ void AssignFromDesc(const CDynPtrArray& source);
	// !DECL 0x00436f20 END
};

STATIC_ASSERT(sizeof(CDynPtrArray) == 16);

#endif
