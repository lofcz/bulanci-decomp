#pragma once

#include "CDSWav.h"
#include "CDSResInfo.h"

class CDSWavStream : public CDSWav, public IDSStreamable, public IDSResource {
    static CDSInterfaceLink streamableLink;
    static CDSInterfaceLink resourceLink;

public:
    enum { ClassId = 0x2b };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { ReleaseRef(); }

    virtual ClassRegEntry* GetObjectClassTable();

    virtual void Serialize(IDSStream* stream);

    static void* CreateObject();

    virtual void Deserialize(IDSStream* stream);
};

STATIC_ASSERT(sizeof(CDSWavStream) == 0x40);
