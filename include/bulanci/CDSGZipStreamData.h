#pragma once

#include "IDSInterface.h"

class CDSGZipStreamData : public CDSObject, public IDSReferenced {
    static CDSInterfaceLink referencedLink;

    friend class CDSGZipStream;

    LONGLONG uncompressedSize;
    uint offsetCount;
    LONGLONG* offsets;

public:
    DS_DECLARE_CLASS(0x24);

    CDSGZipStreamData() : offsets(0) {}
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSGZipStreamData();
};

C_ASSERT(sizeof(CDSGZipStreamData) == 0x20);
