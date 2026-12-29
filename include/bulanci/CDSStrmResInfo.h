#pragma once

#include "CDSResInfo.h"

class CDSStrmResInfo : public CDSResInfo {
    LONGLONG streamOffset;
    uint payloadSize;

public:
    DS_DECLARE_CLASS(0x5a);

    CDSStrmResInfo() {}
    explicit CDSStrmResInfo(uint key) : CDSResInfo(key) {}
    LONGLONG GetStreamOffset() const { return streamOffset; }
    uint GetPayloadSize() const { return payloadSize; }

    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);
    virtual ClassRegEntry* GetObjectClassTable();
};

C_ASSERT(sizeof(CDSStrmResInfo) == 0x28);
