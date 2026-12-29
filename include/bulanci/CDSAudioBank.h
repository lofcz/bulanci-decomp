#ifndef BULANCI_CDS_AUDIO_BANK_H
#define BULANCI_CDS_AUDIO_BANK_H

#include "CDSPtrSlotVec.h"
#include "CDSDirectSound.h"
#include "CDSResInfo.h"
#include "IDSAudioSource.h"
#include "IDSStream.h"

class CDSAudioBank : public CDSObject, public IDSReferenced, public IDSResource,
                     public IDSStreamable, public CDSDSPtr {
    // !DECL 0x00429280 BEGIN
    struct SampleReader;
    // !DECL 0x00429280 END
    enum { BankSampleRate = 22050 };
    CDSPtrSlotVec samples;

    IDSAudioSource* GetSample(uint index) const {
        return static_cast<IDSAudioSource*>(samples.entries[index]);
    }

public:
    enum { ClassId = 0x43 };

    enum SampleIndex {
        SwitchSample = 0,
        RadioPressSample = 14,
        ReloadSample = 16,
        StartStopSample = 17,
        CountdownSample = 18,
        IconClickSample = 20,
        HistorySample = 24,
        ExitSample = 25,
        QuitSample = 26,
        StartGameSample = 27,
        PlaySample = 28,
        ScoreSample = 29,
        VolumePreviewSample = 30,
        TeleportSample = 36
    };

    virtual void ReleaseObject() { ReleaseRef(); }
    virtual CDSObject* GetOwner() { return this; }
    virtual void Serialize(IDSStream*) {}

    // !DECL 0x00422430 BEGIN
    static CDSAudioPlayer* TriggerBankSample(uint channel, CDSAudioBank* bank, int index, int pan,
                                             IDSEventHandler* receiver, bool preload);
    // !DECL 0x00422430 END
    // !DECL 0x00429240 BEGIN
    void ReleaseSampleSlots();
    // !DECL 0x00429240 END
    // !DECL 0x004292f0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004292f0 END
    // !DECL 0x00429310 BEGIN
    // !DECL 0x00429310 END
    // !DECL 0x00429320 BEGIN
    // !DECL 0x00429320 END
    // !DECL 0x00429330 BEGIN
    // !DECL 0x00429330 END
    // !DECL 0x004293e0 BEGIN
    ~CDSAudioBank();
    // !DECL 0x004293e0 END
    // !DECL 0x00429600 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x00429600 END

    // !DECL 0x00429470 BEGIN
    static void* __cdecl Create();
    // !DECL 0x00429470 END
    // !DECL 0x004294b0 BEGIN
    // !DECL 0x004294b0 END
};

STATIC_ASSERT(sizeof(CDSAudioBank) == 0x20);

extern ClassRegEntry audioBankClass;

#endif
