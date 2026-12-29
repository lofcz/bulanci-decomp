#pragma once

#include "CDSMpx.h"
#include "CDSResInfo.h"

extern ClassRegEntry mpxStreamClass;

class CDSMpxStream : public CDSMpx, public IDSStreamable, public IDSResource {
public:
    enum { ClassId = 0x30 };

    virtual void ReleaseObject() { ReleaseRef(); }
    virtual CDSObject* GetOwner() { return this; }
    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);
    virtual ClassRegEntry* GetObjectClassTable();

    static void* __cdecl CreateObject();
};

STATIC_ASSERT(sizeof(CDSMpxStream) == 0x48);
