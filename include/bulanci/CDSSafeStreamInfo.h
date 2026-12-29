#pragma once

#include "CDSChained.h"
#include "IDSStream.h"

class CDSSafeStreamInfo : public CDSChained {
    friend class CDSSafeStream;

    DWORD threadId;
    CDSStreamRef source;

public:
    DS_DECLARE_CLASS(CDSSafeStreamInfo);

    CDSSafeStreamInfo() {}
    CDSSafeStreamInfo(DWORD id, IDSStream* stream) : threadId(id), source(stream) {}
};

C_ASSERT(sizeof(CDSSafeStreamInfo) == 0x18);
