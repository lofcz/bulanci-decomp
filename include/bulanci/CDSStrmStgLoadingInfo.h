#ifndef BULANCI_CDS_STRM_STG_LOADING_INFO_H
#define BULANCI_CDS_STRM_STG_LOADING_INFO_H

#include "CDSChained.h"

class CDSStrmStgLoadingInfo : public CDSChained {
public:
    enum { ClassId = 0x52 };

    DWORD threadId;
    uint depth;

    CDSStrmStgLoadingInfo() : depth(0) {}
    explicit CDSStrmStgLoadingInfo(DWORD id) : threadId(id), depth(0) {}

    // !DECL 0x00433db0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00433db0 END
    // !DECL 0x004340c0 BEGIN
    static void* CreateObject();
    // !DECL 0x004340c0 END
};

STATIC_ASSERT(sizeof(CDSStrmStgLoadingInfo) == 0x18);

#endif
