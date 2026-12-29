#include "CDSStreams.h"
#include "CDSAudioBank.h"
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
        stream->ReadValue(sourceKey);
        IDSStorage* storage = info ? info->owner : 0;
        CDSObject* resource = storage->GetResource(sourceKey, 0);
        source.Attach(resource, IDSAudioSource::interfaceInfo);

        uint skipBytes;
        int sampleCount;
        stream->ReadValue(skipBytes);
        stream->ReadValue(sampleCount);
        LONGLONG sampleTable = stream->TellPosition();
        samples.Resize(sampleCount);
        for (int i = 0; i < sampleCount; ++i)
            samples[i] = 0;

        SampleReader reader(source);
        if (skipBytes && directSound->HasAudioDevice()) {
            skipBytes = BytesAtSourceRate(source->format, skipBytes);
            CDSHeapBuffer discard(skipBytes);
            source->Read(reader.cursor, discard.get(), skipBytes);
        }
        stream->Seek(sampleTable, IDSStream::SeekFromStart);
        for (int i = 0; i < sampleCount; ++i) {
            uint sampleBytes;
            stream->ReadValue(sampleBytes);
            sampleBytes = BytesAtSourceRate(source->format, sampleBytes);
            LONGLONG nextEntry = stream->TellPosition();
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
