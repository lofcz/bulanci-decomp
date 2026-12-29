#pragma once

#include "CDSChained.h"
#include "IDSStream.h"

class CDSSafeStreamInfo : public CDSChained {
    friend class CDSSafeStream;

    DWORD threadId;
    CDSStreamRef source;

public:
    DS_DECLARE_CLASS(0x51);

    CDSSafeStreamInfo() {}
    CDSSafeStreamInfo(DWORD id, IDSStream* stream) : threadId(id), source(stream) {}
    virtual ClassRegEntry* GetObjectClassTable();
};

C_ASSERT(sizeof(CDSSafeStreamInfo) == 0x18);
