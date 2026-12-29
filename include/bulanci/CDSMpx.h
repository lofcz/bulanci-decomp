#pragma once

#include "IDSAudioSource.h"
#include "CDSDSPtr.h"
#include "IDSStream.h"

class CDSMpx : public CDSObject, public IDSAudioSource, public IDSReferenced, public CDSDSPtr {
    static CDSInterfaceLink audioSourceLink;
    static CDSInterfaceLink referencedLink;

protected:
    CDSStreamRef source;
    LONGLONG dataOffset;
    uint encodedBytes;

public:
    DS_DECLARE_CLASS(0x2e);

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { ReleaseRef(); }
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSMpx();
    static int QuantizeSample(int sample);
    virtual void Close(Handle handle);
    virtual void Read(Handle& handle, void* buffer, uint size);
    virtual Handle Open();
    virtual void Preload();
};

C_ASSERT(sizeof(CDSMpx) == 0x38);
