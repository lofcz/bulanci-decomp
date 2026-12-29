#ifndef BULANCI_CDS_AUDIO_BANK_SAMPLE_H
#define BULANCI_CDS_AUDIO_BANK_SAMPLE_H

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
    // !DECL 0x004291d0 BEGIN
    virtual void Read(void** handle, void* output, uint size);
    // !DECL 0x004291d0 END
    virtual void Close(void*) {}
    // !DECL 0x00429340 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00429340 END
    // !DECL 0x00429350 BEGIN
    // !DECL 0x00429350 END
    // !DECL 0x00429360 BEGIN
    // !DECL 0x00429360 END
    // !DECL 0x00429370 BEGIN
    // !DECL 0x00429370 END
    // !DECL 0x004294d0 BEGIN
    static void* CreateObject();
    // !DECL 0x004294d0 END
    // !DECL 0x00429510 BEGIN
    // !DECL 0x00429510 END

    // !DECL 0x00429530 BEGIN
    CDSAudioBankSample(IDSAudioSource* source, void** cursor, uint bytes);
    // !DECL 0x00429530 END
};

STATIC_ASSERT(sizeof(CDSAudioBankSample) == 0x24);

#endif
