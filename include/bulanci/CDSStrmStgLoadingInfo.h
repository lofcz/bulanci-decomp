#ifndef _C_D_S_STRM_STG_LOADING_INFO
#define _C_D_S_STRM_STG_LOADING_INFO

#include "CDSChained.h"

class CDSStrmStgLoadingInfo : public CDSChained {
public:
    DWORD threadId;
    uint depth;

    CDSStrmStgLoadingInfo() : depth(0) {}
    explicit CDSStrmStgLoadingInfo(DWORD id) : depth(0) {
        threadId = id;
    }

	// !DECL 0x00433db0 BEGIN
	/* 433DB0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00433db0 END
	// !DECL 0x004340c0 BEGIN
	/* 4340C0 */ static void* CreateObject();
	// !DECL 0x004340c0 END
};

STATIC_ASSERT(sizeof(CDSStrmStgLoadingInfo) == 0x18);
#endif
