#ifndef _C_SESSION_ITEM
#define _C_SESSION_ITEM

#include "CListBoxItem.h"
#include <Guiddef.h>

class CSessionItem : public CListBoxItem {
public:
	// src: REASONED Session enumeration copies the instance GUID after the label.
	GUID sessionGuid;
	// !DECL 0x0040b770 BEGIN
	/* 40B770 */ uchar* CSessionItem_GetTypeDescriptor();
	// !DECL 0x0040b770 END
	// !DECL 0x0040e8b0 BEGIN
	/* 40E8B0 */ void* CSessionItem_Initialize(DPEnumSessionInfo* param_1);
	// !DECL 0x0040e8b0 END
};
STATIC_ASSERT(sizeof(CSessionItem) == 0x24);

#endif
