#pragma once

#include "CDSResInfo.h"

class CDSStrmResInfo : public CDSResInfo {
    longlong streamOffset;
    uint payloadSize;
public:
    enum { ClassId = 0x5a };
    static ClassRegEntry classInfo;

    CDSStrmResInfo() {}
    explicit CDSStrmResInfo(uint key) : CDSResInfo(key) {}
    longlong GetStreamOffset() const { return streamOffset; }
    uint GetPayloadSize() const { return payloadSize; }

    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);
    virtual ClassRegEntry* GetObjectClassTable();
    static void* CreateObject();
};

STATIC_ASSERT(sizeof(CDSStrmResInfo) == 0x28);
