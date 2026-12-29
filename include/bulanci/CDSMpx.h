#ifndef BULANCI_CDS_MPX_H
#define BULANCI_CDS_MPX_H

#include "IDSAudioSource.h"
#include "CDSDSPtr.h"
#include "IDSStream.h"

extern ClassRegEntry mpxClass;

class CDSMpx : public CDSObject, public IDSAudioSource, public IDSReferenced, public CDSDSPtr {
protected:
    CDSStreamRef source;
    longlong dataOffset;
    uint encodedBytes;

public:
    enum { ClassId = 0x2e };

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { ReleaseRef(); }
    // !DECL 0x00432f10 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00432f10 END
    // !DECL 0x00432f20 BEGIN
    // !DECL 0x00432f20 END
    // !DECL 0x00432f30 BEGIN
    // !DECL 0x00432f30 END
    // !DECL 0x00432f40 BEGIN
    virtual ~CDSMpx();
    // !DECL 0x00432f40 END
    // !DECL 0x00432fc0 BEGIN
    // !DECL 0x00432fc0 END
    // !DECL 0x00446670 BEGIN
    static int QuantizeSample(int sample);
    // !DECL 0x00446670 END
    // !DECL 0x004466a0 BEGIN
    virtual void Close(void* handle);
    // !DECL 0x004466a0 END
    // !DECL 0x004469a0 BEGIN
    virtual void Read(void** handle, void* buffer, uint size);
    // !DECL 0x004469a0 END
    // !DECL 0x004469c0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x004469c0 END
    // !DECL 0x00446b00 BEGIN
    virtual void* Open();
    // !DECL 0x00446b00 END
    // !DECL 0x00446b90 BEGIN
    virtual void GetSourceInfo();
    // !DECL 0x00446b90 END
};

STATIC_ASSERT(sizeof(CDSMpx) == 0x38);

#endif
