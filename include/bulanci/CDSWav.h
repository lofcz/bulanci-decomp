#pragma once

#include "IDSAudioSource.h"
#include "IDSStream.h"
#include "CDSDSPtr.h"

class CDSWav : public CDSObject, public IDSAudioSource, public IDSReferenced, public CDSDSPtr {
protected:
    CDSStreamRef source;
    longlong dataOffset;
public:
    enum { ClassId = 0x29 };

    static void* CreateObject();
    virtual CDSObject* GetOwner() { return this; }
    virtual void GetSourceInfo();
    virtual void Close(void*) {}
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void ReleaseObject();
    virtual void* Open();
    virtual void Read(void** handle, void* buffer, uint size);
};

STATIC_ASSERT(sizeof(CDSWav) == 0x30);
