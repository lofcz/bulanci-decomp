#pragma once

#include "IDSAudioSource.h"
#include "CDSDSPtr.h"
#include "IDSStream.h"

class CDSMpx : public CDSObject, public IDSAudioSource, public IDSReferenced, public CDSDSPtr {
    static CDSInterfaceLink audioSourceLink;
    static CDSInterfaceLink referencedLink;

protected:
    CDSStreamRef source;
    longlong dataOffset;
    uint encodedBytes;
public:
    enum { ClassId = 0x2e };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { ReleaseRef(); }
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSMpx();
    static int QuantizeSample(int sample);
    virtual void Close(Handle handle);
    virtual void Read(Handle& handle, void* buffer, uint size);
    static void* __cdecl CreateObject();
    virtual Handle Open();
    virtual void Preload();
};

STATIC_ASSERT(sizeof(CDSMpx) == 0x38);
