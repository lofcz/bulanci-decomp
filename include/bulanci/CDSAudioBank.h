#pragma once

#include "CDSPtrSlotVec.h"
#include "CDSDirectSound.h"
#include "CDSResInfo.h"
#include "IDSAudioSource.h"
#include "IDSStream.h"

class CDSAudioPlayer;

class CDSAudioBank
    : public CDSObject,
      public IDSReferenced,
      public IDSResource,
      public IDSStreamable,
      public CDSDSPtr {
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink resourceLink;
    static CDSInterfaceLink streamableLink;

    struct SampleReader;
    enum { BankSampleRate = 22050 };
    CDSPtrSlotVec samples;

    static uint BytesAtSourceRate(const IDSAudioSource::Format& source, uint bankBytes) {
        return source.sampleRate * bankBytes / BankSampleRate;
    }

    IDSAudioSource* GetSample(uint index) const { return samples.Get<IDSAudioSource>(index); }

public:
    enum { ClassId = 0x43 };
    static ClassRegEntry classInfo;

    virtual void ReleaseObject() { ReleaseRef(); }
    virtual CDSObject* GetOwner() { return this; }
    virtual void Serialize(IDSStream*) {}

    static CDSAudioPlayer* TriggerBankSample(
        uint channel, CDSAudioBank* bank, int sampleIndex, int pan = DSBPAN_CENTER,
        IDSEventHandler* receiver = NULL, bool preload = true);
    void ReleaseSampleSlots();
    virtual ClassRegEntry* GetObjectClassTable();
    ~CDSAudioBank();
    virtual void Deserialize(IDSStream* stream);

    static void* __cdecl CreateObject();
};

C_ASSERT(sizeof(CDSAudioBank) == 0x20);
