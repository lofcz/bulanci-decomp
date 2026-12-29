#pragma once

#include "CDSWav.h"
#include "CDSResInfo.h"

class CDSWavStream : public CDSWav, public IDSStreamable, public IDSResource {
    static CDSInterfaceLink streamableLink;
    static CDSInterfaceLink resourceLink;

public:
    DS_DECLARE_CLASS(0x2b);

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { ReleaseRef(); }

    virtual ClassRegEntry* GetObjectClassTable();

    virtual void Serialize(IDSStream* stream);

    virtual void Deserialize(IDSStream* stream);
};

C_ASSERT(sizeof(CDSWavStream) == 0x40);
