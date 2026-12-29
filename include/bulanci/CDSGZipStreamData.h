#ifndef BULANCI_CDS_GZIP_STREAM_DATA_H
#define BULANCI_CDS_GZIP_STREAM_DATA_H

#include "IDSInterface.h"

class CDSGZipStreamData : public CDSObject, public IDSReferenced {
    friend class CDSGZipStream;

    longlong uncompressedSize;
    uint offsetCount;
    longlong* offsets;

public:
    enum { ClassId = 0x24 };

    CDSGZipStreamData() : offsets(0) {}
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    // !DECL 0x00435470 BEGIN
    static void* CreateObject();
    // !DECL 0x00435470 END
    // !DECL 0x00434fa0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00434fa0 END
    // !DECL 0x00434fc0 BEGIN
    virtual ~CDSGZipStreamData();
    // !DECL 0x00434fc0 END
};

STATIC_ASSERT(sizeof(CDSGZipStreamData) == 0x20);

#endif
