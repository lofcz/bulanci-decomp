#ifndef BULANCI_CDS_MPX_STREAM_H
#define BULANCI_CDS_MPX_STREAM_H

#include "CDSMpx.h"
#include "CDSResInfo.h"

extern ClassRegEntry mpxStreamClass;

class CDSMpxStream : public CDSMpx, public IDSStreamable, public IDSResource {
public:
    enum { ClassId = 0x30 };

    virtual void ReleaseObject() { ReleaseRef(); }
    virtual CDSObject* GetOwner() { return this; }
    // !DECL 0x00433180 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x00433180 END
    // !DECL 0x00432eb0 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x00432eb0 END
    // !DECL 0x00432fe0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00432fe0 END
    // !DECL 0x00432ff0 BEGIN
    // !DECL 0x00432ff0 END
    // !DECL 0x00433000 BEGIN
    // !DECL 0x00433000 END

    // !DECL 0x00433020 BEGIN
    // !DECL 0x00433020 END
    // !DECL 0x00433030 BEGIN
    // !DECL 0x00433030 END
    // !DECL 0x00433080 BEGIN
    // !DECL 0x00433080 END
    // !DECL 0x00433090 BEGIN
    // !DECL 0x00433090 END
    // !DECL 0x004330b0 BEGIN
    // !DECL 0x004330b0 END
    // !DECL 0x00433160 BEGIN
    // !DECL 0x00433160 END
    // !DECL 0x00433110 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00433110 END
};

STATIC_ASSERT(sizeof(CDSMpxStream) == 0x48);

#endif
