#ifndef BULANCI_CDS_STRM_RES_INFO_H
#define BULANCI_CDS_STRM_RES_INFO_H

#include "CDSResInfo.h"

class CDSStrmResInfo : public CDSResInfo {
    longlong streamOffset;
    uint storedSize;

public:
    enum { ClassId = 0x5a };

    CDSStrmResInfo() {}
    explicit CDSStrmResInfo(uint key) : CDSResInfo(key) {}
    longlong GetStreamOffset() const { return streamOffset; }
    uint GetStoredSize() const { return storedSize; }

    // !DECL 0x00433940 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x00433940 END
    // !DECL 0x00433980 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x00433980 END
    // !DECL 0x00433a90 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00433a90 END
    // !DECL 0x00433d80 BEGIN
    static void* CreateObject();
    // !DECL 0x00433d80 END
};

STATIC_ASSERT(sizeof(CDSStrmResInfo) == 0x28);

#endif
