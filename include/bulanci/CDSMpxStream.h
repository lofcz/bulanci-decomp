#pragma once

#include "CDSMpx.h"
#include "CDSResInfo.h"

class CDSMpxStream : public CDSMpx, public IDSStreamable, public IDSResource {
    static CDSInterfaceLink streamableLink;
    static CDSInterfaceLink resourceLink;

public:
    DS_DECLARE_CLASS(CDSMpxStream);

    virtual void ReleaseObject() { ReleaseRef(); }
    virtual CDSObject* GetOwner() { return this; }
    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);
};

C_ASSERT(sizeof(CDSMpxStream) == 0x48);
