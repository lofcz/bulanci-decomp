#pragma once

#include "IDSInterface.h"

class CDSGZipStreamData : public CDSObject, public IDSReferenced {
    static CDSInterfaceLink referencedLink;

    friend class CDSGZipStream;

    longlong uncompressedSize;
    uint offsetCount;
    longlong* offsets;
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

STATIC_ASSERT(sizeof(CDSGZipStreamData) == 0x20);
