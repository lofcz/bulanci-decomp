#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CBulanci.h"
#include "CDSAudioBankSample.h"
#include "CDSException.h"
#include "CDSHeapBuffer.h"
#include "IDSStorage.h"

ClassRegEntry CDSAudioBank::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSAudioBank::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSAudioBank, IDSReferenced>);

CDSInterfaceLink CDSAudioBank::resourceLink(&classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CDSAudioBank, IDSResource>);

CDSInterfaceLink CDSAudioBank::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSAudioBank, IDSStreamable>);

CDSAudioPlayer* CDSAudioBank::TriggerBankSample(uint channel, CDSAudioBank* bank, int sampleIndex, int pan,
                                                IDSEventHandler* receiver, bool preload) {
    if (!bank)
        bank = CBulanci::GetApp()->defaultSoundBank;
    return CDSAudioPlayer::Create(channel, bank->GetSample(sampleIndex), pan, receiver, preload);
}

void CDSAudioBank::ReleaseSampleSlots() {
    uint i = samples.count;
    while (i) {
        IDSAudioSource* sample = GetSample(--i);
        if (sample)
            sample->ReleaseObject();
    }
    samples.Resize(0);
}

ClassRegEntry* CDSAudioBank::GetObjectClassTable() {
    return &classInfo;
}

CDSAudioBank::~CDSAudioBank() {
    ReleaseSampleSlots();
}

struct CDSAudioBank::SampleReader {
    CDSReference<IDSAudioSource> source;
    IDSAudioSource::Handle cursor;

    explicit SampleReader(IDSAudioSource* audio) {
        source = audio;
        audio->AddRef();
        cursor = source->Open();
    }

    ~SampleReader() { source->Close(cursor); }
};

void CDSAudioBank::Deserialize(IDSStream* stream) {
    ReleaseSampleSlots();
    CDSReference<IDSAudioSource> source;
    try {
        uint sourceKey;
        stream->ReadBytes(&sourceKey, sizeof(sourceKey));
        IDSStorage* storage = info ? info->owner : 0;
        CDSObject* resource = storage->GetResource(sourceKey, 0);
        source.Attach(resource, IDSAudioSource::interfaceInfo);

        uint skipBytes;
        int sampleCount;
        stream->ReadBytes(&skipBytes, sizeof(skipBytes));
        stream->ReadBytes(&sampleCount, sizeof(sampleCount));
        longlong sampleTable = stream->TellPosition();
        samples.Resize(sampleCount);
        for (int i = 0; i < sampleCount; ++i)
            samples[i] = 0;

        SampleReader reader(source);
        if (skipBytes && directSound->HasAudioDevice()) {
            skipBytes = source->format.sampleRate * skipBytes / BankSampleRate;
            CDSHeapBuffer discard(skipBytes);
            source->Read(reader.cursor, discard.get(), skipBytes);
        }
        stream->Seek(sampleTable, IDSStream::SeekFromStart);
        for (int i = 0; i < sampleCount; ++i) {
            uint sampleBytes;
            stream->ReadBytes(&sampleBytes, sizeof(sampleBytes));
            sampleBytes = source->format.sampleRate * sampleBytes / BankSampleRate;
            longlong nextEntry = stream->TellPosition();
            IDSAudioSource* sample = new CDSAudioBankSample(source, reader.cursor, sampleBytes);
            samples[i] = sample;
            stream->Seek(nextEntry, IDSStream::SeekFromStart);
        }
    } catch (CDSException*) {
        if (source)
            ReleaseSampleSlots();
        throw;
    }
}

void* __cdecl CDSAudioBank::CreateObject() {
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
    player->Init(source, flags, receiver, channel);
    if (pan)
        player->SetPan(pan);
    return player;
}
