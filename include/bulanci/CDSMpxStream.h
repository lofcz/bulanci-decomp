#pragma once

#include "CDSMpx.h"
#include "CDSResInfo.h"

class CDSMpxStream : public CDSMpx, public IDSStreamable, public IDSResource {
    static CDSInterfaceLink streamableLink;
    static CDSInterfaceLink resourceLink;

public:
    enum { ClassId = 0x30 };
    static ClassRegEntry classInfo;

    virtual void ReleaseObject() { ReleaseRef(); }
    virtual CDSObject* GetOwner() { return this; }
    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);
    virtual ClassRegEntry* GetObjectClassTable();

    static void* __cdecl CreateObject();
};

STATIC_ASSERT(sizeof(CDSMpxStream) == 0x48);
