#pragma once

#include "CDSChained.h"

class CDSStrmStgLoadingInfo : public CDSChained {
public:
    DS_DECLARE_CLASS(0x52);

    DWORD threadId;
    uint depth;

    CDSStrmStgLoadingInfo() : depth(0) {}
    explicit CDSStrmStgLoadingInfo(DWORD id) : threadId(id), depth(0) {}

    virtual ClassRegEntry* GetObjectClassTable();
};

C_ASSERT(sizeof(CDSStrmStgLoadingInfo) == 0x18);
