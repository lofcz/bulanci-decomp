#pragma once

#include "IDSAudioSource.h"
#include "CDSHeapBuffer.h"
#include "CDSDSPtr.h"

class CDSAudioBankSample : public CDSObject, public IDSAudioSource, public IDSReferenced, public CDSDSPtr {
    CDSHeapBuffer pcmData;
    CDSAudioBankSample() {}
public:
    enum { ClassId = 0x44 };

    virtual void ReleaseObject() { ReleaseRef(); }
    virtual CDSObject* GetOwner() { return this; }

    virtual void GetSourceInfo() {}
    virtual void* Open() { return 0; }
    virtual void Read(void** handle, void* output, uint size);
    virtual void Close(void*) {}
    virtual ClassRegEntry* GetObjectClassTable();
    static void* CreateObject();

    CDSAudioBankSample(IDSAudioSource* source, void** cursor, uint bytes);
};

STATIC_ASSERT(sizeof(CDSAudioBankSample) == 0x24);
