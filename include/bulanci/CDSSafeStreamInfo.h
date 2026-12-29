#pragma once

#include "CDSChained.h"
#include "IDSStream.h"

class CDSSafeStreamInfo : public CDSChained {
    friend class CDSSafeStream;

    DWORD threadId;
    CDSStreamRef source;
public:
    enum { ClassId = 0x51 };
    static ClassRegEntry classInfo;

    CDSSafeStreamInfo() {}
    CDSSafeStreamInfo(DWORD id, IDSStream* stream) : threadId(id), source(stream) {}
    static void* CreateObject();
    virtual ClassRegEntry* GetObjectClassTable();
};

STATIC_ASSERT(sizeof(CDSSafeStreamInfo) == 0x18);
