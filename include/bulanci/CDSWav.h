#pragma once

#include "IDSAudioSource.h"
#include "IDSStream.h"
#include "CDSDSPtr.h"

class CDSWav : public CDSObject, public IDSAudioSource, public IDSReferenced, public CDSDSPtr {
    static CDSInterfaceLink audioSourceLink;
    static CDSInterfaceLink referencedLink;

protected:
    CDSStreamRef source;
    LONGLONG dataOffset;

public:
    enum { ClassId = 0x29 };
    static ClassRegEntry classInfo;

    static void* CreateObject();
    virtual CDSObject* GetOwner() { return this; }
    virtual void Preload();
    virtual void Close(Handle) {}
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void ReleaseObject();
    virtual Handle Open();
    virtual void Read(Handle& offset, void* buffer, uint size);
};

C_ASSERT(sizeof(CDSWav) == 0x30);
