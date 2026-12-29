#pragma once

#include "IDSAudioSource.h"
#include "CDSHeapBuffer.h"
#include "CDSDSPtr.h"

class CDSAudioBankSample : public CDSObject, public IDSAudioSource, public IDSReferenced, public CDSDSPtr {
    static CDSInterfaceLink audioSourceLink;
    static CDSInterfaceLink referencedLink;

    CDSHeapBuffer pcmData;
    CDSAudioBankSample() {}
public:
    enum { ClassId = 0x44 };
    static ClassRegEntry classInfo;

    virtual void ReleaseObject() { ReleaseRef(); }
    virtual CDSObject* GetOwner() { return this; }

    virtual void Preload() {}
    virtual Handle Open() { return 0; }
    virtual void Read(Handle& offset, void* output, uint size);
    virtual void Close(Handle) {}
    virtual ClassRegEntry* GetObjectClassTable();
    static void* CreateObject();

    CDSAudioBankSample(IDSAudioSource* source, Handle& cursor, uint bytes);
};

STATIC_ASSERT(sizeof(CDSAudioBankSample) == 0x24);
