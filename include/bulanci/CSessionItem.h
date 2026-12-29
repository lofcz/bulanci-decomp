#ifndef _C_SESSION_ITEM
#define _C_SESSION_ITEM

#include "CListBoxItem.h"
#include "CDSDirectPlay.h"

class CSessionItem : public CListBoxItem {
public:
    CSessionItem() {}

    // !DECL 0x0040e880 BEGIN
    /* 40E880 */ static void* CreateObject();
    // !DECL 0x0040e880 END
	// src: REASONED Session enumeration copies the instance GUID after the label.
	GUID sessionGuid;
	// !DECL 0x0040b770 BEGIN
	/* 40B770 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040b770 END
	// !DECL 0x0040e8b0 BEGIN
	/* 40E8B0 */ explicit CSessionItem(const CDSDirectPlay::Session* session);
	// !DECL 0x0040e8b0 END
};
STATIC_ASSERT(sizeof(CSessionItem) == 0x24);

#endif
