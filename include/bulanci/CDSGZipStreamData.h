#pragma once

#include "IDSInterface.h"

class CDSGZipStreamData : public CDSObject, public IDSReferenced {
    static CDSInterfaceLink referencedLink;

    friend class CDSGZipStream;

    LONGLONG uncompressedSize;
    uint offsetCount;
    LONGLONG* offsets;

public:
    enum { ClassId = 0x24 };
    static ClassRegEntry classInfo;

    CDSGZipStreamData() : offsets(0) {}
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    static void* CreateObject();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSGZipStreamData();
};

C_ASSERT(sizeof(CDSGZipStreamData) == 0x20);
