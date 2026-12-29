#ifndef BULANCI_CDS_SAFE_STREAM_INFO_H
#define BULANCI_CDS_SAFE_STREAM_INFO_H

#include "CDSChained.h"
#include "IDSStream.h"

class CDSSafeStreamInfo : public CDSChained {
    friend class CDSSafeStream;

    DWORD threadId;
    CDSStreamRef source;

public:
    enum { ClassId = 0x51 };

    CDSSafeStreamInfo() {}
    CDSSafeStreamInfo(DWORD id, IDSStream* stream) : threadId(id), source(stream) {}
    // !DECL 0x00447050 BEGIN
    static void* CreateObject();
    // !DECL 0x00447050 END
    // !DECL 0x00446cb0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00446cb0 END
    // !DECL 0x00446cc0 BEGIN
    // !DECL 0x00446cc0 END
    // !DECL 0x00446cd0 BEGIN
    // !DECL 0x00446cd0 END
    // !DECL 0x00447080 BEGIN
    // !DECL 0x00447080 END
};

STATIC_ASSERT(sizeof(CDSSafeStreamInfo) == 0x18);

#endif
