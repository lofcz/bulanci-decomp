#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CBulanci.h"
#include "CDSAudioBankSample.h"
#include "CDSException.h"
#include "CDSHeapBuffer.h"
#include "IDSStorage.h"

// !FUNC 0x0047c4b0 BEGIN
ClassRegEntry audioBankClass(CDSAudioBank::ClassId, &objectClass, CDSAudioBank::Create);
// !FUNC 0x0047c4b0 END

// !FUNC 0x0047e550 BEGIN
// !FUNC 0x0047e550 END

// !FUNC 0x0047c4e0 BEGIN
CDSInterfaceLink audioBankReferenced(&audioBankClass, &referencedInterface,
    CastClassInterface<CDSAudioBank, IDSReferenced>);
// !FUNC 0x0047c4e0 END

// !FUNC 0x0047e560 BEGIN
// !FUNC 0x0047e560 END

// !FUNC 0x0047c510 BEGIN
CDSInterfaceLink audioBankResource(&audioBankClass, &resourceInterface,
    CastClassInterface<CDSAudioBank, IDSResource>);
// !FUNC 0x0047c510 END

// !FUNC 0x0047e570 BEGIN
// !FUNC 0x0047e570 END

// !FUNC 0x0047c540 BEGIN
CDSInterfaceLink audioBankStreamable(&audioBankClass, &streamableInterface,
    CastClassInterface<CDSAudioBank, IDSStreamable>);
// !FUNC 0x0047c540 END

// !FUNC 0x0047e580 BEGIN
// !FUNC 0x0047e580 END

// !FUNC 0x00422430 BEGIN
CDSAudioPlayer* CDSAudioBank::TriggerBankSample(uint channel, CDSAudioBank* bank, int index, int pan,
                                                IDSEventHandler* receiver, bool preload) {
    if (!bank)
        bank = static_cast<CBulanci*>(dsApp)->defaultSoundBank;
    return CDSAudioPlayer::Create(channel, bank->GetSample(index), pan, receiver, preload);
}
// !FUNC 0x00422430 END

// !FUNC 0x00429240 BEGIN
void CDSAudioBank::ReleaseSampleSlots() {
    uint i = samples.count;
    while (i) {
        IDSAudioSource* sample = GetSample(--i);
        if (sample)
            sample->ReleaseObject();
    }
    samples.CDSPtrSlotVec_Resize(0);
}
// !FUNC 0x00429240 END

// !FUNC 0x004292f0 BEGIN
ClassRegEntry* CDSAudioBank::GetObjectClassTable() {
    return &audioBankClass;
}
// !FUNC 0x004292f0 END

// !FUNC 0x00429310 BEGIN
// !FUNC 0x00429310 END

// !FUNC 0x00429320 BEGIN
// !FUNC 0x00429320 END

// !FUNC 0x00429330 BEGIN
// !FUNC 0x00429330 END

// !FUNC 0x004293e0 BEGIN
CDSAudioBank::~CDSAudioBank() {
    ReleaseSampleSlots();
}
// !FUNC 0x004293e0 END

struct CDSAudioBank::SampleReader {
    CDSStreamReference<IDSAudioSource> source;
    void* cursor;

    explicit SampleReader(IDSAudioSource* audio) {
        source = audio;
        audio->AddRef();
        cursor = source->Open();
    }

    // !FUNC 0x00429280 BEGIN
    ~SampleReader() { source->Close(cursor); }
    // !FUNC 0x00429280 END
};

// !FUNC 0x00429600 BEGIN
void CDSAudioBank::Deserialize(IDSStream* stream) {
    ReleaseSampleSlots();
    CDSStreamReference<IDSAudioSource> source;
    try {
        uint sourceKey;
        stream->ReadBytes(&sourceKey, sizeof(sourceKey));
        IDSStorage* storage = info ? info->owner : 0;
        CDSObject* resource = storage->GetResource(sourceKey, 0);
        if (resource)
            source = static_cast<IDSAudioSource*>(resource->CheckedCast(audioSourceInterface.id));

        uint skipBytes;
        int sampleCount;
        stream->ReadBytes(&skipBytes, sizeof(skipBytes));
        stream->ReadBytes(&sampleCount, sizeof(sampleCount));
        longlong sampleTable = stream->TellPosition();
        samples.CDSPtrSlotVec_Resize(sampleCount);
        for (int i = 0; i < sampleCount; ++i)
            samples.entries[i] = 0;

        SampleReader reader(source);
        if (skipBytes && currentSound->HasAudioDevice()) {
            skipBytes = source->format.sampleRate * skipBytes / BankSampleRate;
            CDSHeapBuffer discard(skipBytes);
            source->Read(&reader.cursor, discard.get(), skipBytes);
        }
        stream->Seek(sampleTable, IDSStream::SeekFromStart);
        for (int i = 0; i < sampleCount; ++i) {
            uint sampleBytes;
            stream->ReadBytes(&sampleBytes, sizeof(sampleBytes));
            sampleBytes = source->format.sampleRate * sampleBytes / BankSampleRate;
            longlong nextEntry = stream->TellPosition();
            IDSAudioSource* sample = new CDSAudioBankSample(source, &reader.cursor, sampleBytes);
            samples.entries[i] = sample;
            stream->Seek(nextEntry, IDSStream::SeekFromStart);
        }
    } catch (CDSException*) {
        if (source)
            ReleaseSampleSlots();
        throw;
    }
}
// !FUNC 0x00429600 END

// !FUNC 0x00429470 BEGIN
void* __cdecl CDSAudioBank::Create() {
    return new CDSAudioBank;
}
// !FUNC 0x00429470 END

// !FUNC 0x004294b0 BEGIN
// !FUNC 0x004294b0 END

// !FUNC 0x00422310 BEGIN
CDSAudioPlayer* CDSAudioPlayer::Create(uint channel, IDSAudioSource* source, int pan,
                                       IDSEventHandler* receiver, bool preload) {
    uint flags = 0;
    if (pan || channel == EffectsChannel)
        flags |= DSBCAPS_CTRLPAN;
    if (preload)
        flags |= DSBCAPS_STATIC;
    CDSAudioPlayer* player = new CDSAudioPlayer;
    player->CDSAudioPlayer_Init(source, flags, receiver, channel);
    if (pan)
        player->SetPan(pan);
    return player;
}
// !FUNC 0x00422310 END

