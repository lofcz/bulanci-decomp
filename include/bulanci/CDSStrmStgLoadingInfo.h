#pragma once

#include "CDSChained.h"

class CDSStrmStgLoadingInfo : public CDSChained {
public:
    enum { ClassId = 0x52 };
    static ClassRegEntry classInfo;

    DWORD threadId;
    uint depth;

    CDSStrmStgLoadingInfo() : depth(0) {}
    explicit CDSStrmStgLoadingInfo(DWORD id) : threadId(id), depth(0) {}

    virtual ClassRegEntry* GetObjectClassTable();
    static void* CreateObject();
};

STATIC_ASSERT(sizeof(CDSStrmStgLoadingInfo) == 0x18);
