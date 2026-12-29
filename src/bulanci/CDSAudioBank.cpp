#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CBulanci.h"
#include "CDSAudioBankSample.h"
#include "CDSException.h"
#include "CDSHeapBuffer.h"
#include "IDSStorage.h"

ClassRegEntry audioBankClass(CDSAudioBank::ClassId, &objectClass, CDSAudioBank::Create);

CDSInterfaceLink audioBankReferenced(&audioBankClass, &referencedInterface,
    CastClassInterface<CDSAudioBank, IDSReferenced>);

CDSInterfaceLink audioBankResource(&audioBankClass, &resourceInterface,
    CastClassInterface<CDSAudioBank, IDSResource>);

CDSInterfaceLink audioBankStreamable(&audioBankClass, &streamableInterface,
    CastClassInterface<CDSAudioBank, IDSStreamable>);

CDSAudioPlayer* CDSAudioBank::TriggerBankSample(uint channel, CDSAudioBank* bank, int index, int pan,
                                                IDSEventHandler* receiver, bool preload) {
    if (!bank)
        bank = static_cast<CBulanci*>(dsApp)->defaultSoundBank;
    return CDSAudioPlayer::Create(channel, bank->GetSample(index), pan, receiver, preload);
}

void CDSAudioBank::ReleaseSampleSlots() {
    uint i = samples.count;
    while (i) {
        IDSAudioSource* sample = GetSample(--i);
        if (sample)
            sample->ReleaseObject();
    }
    samples.CDSPtrSlotVec_Resize(0);
}

ClassRegEntry* CDSAudioBank::GetObjectClassTable() {
    return &audioBankClass;
}

CDSAudioBank::~CDSAudioBank() {
    ReleaseSampleSlots();
}

struct CDSAudioBank::SampleReader {
    CDSStreamReference<IDSAudioSource> source;
    void* cursor;

    explicit SampleReader(IDSAudioSource* audio) {
        source = audio;
        audio->AddRef();
        cursor = source->Open();
    }

    ~SampleReader() { source->Close(cursor); }
};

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

void* __cdecl CDSAudioBank::Create() {
    return new CDSAudioBank;
}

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
