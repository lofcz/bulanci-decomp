#include "CDSView.h"
#include "CDSWav.h"
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
#include "CDSEasyMemStream.h"
#include "CDSWavStream.h"
#include "IDSStream.h"

DS_IMPLEMENT_CLASS(CDSWav, CDSObject);
DS_IMPLEMENT_INTERFACE(CDSWav, IDSAudioSource, audioSourceLink);
DS_IMPLEMENT_INTERFACE(CDSWav, IDSReferenced, referencedLink);

void CDSWav::ReleaseObject() {
    ReleaseRef();
}

IDSAudioSource::Handle CDSWav::Open() {
    return 0;
}

void CDSWav::Read(Handle& offset, void* buffer, uint size) {
    if (!buffer)
        return;
    uchar* destination = static_cast<uchar*>(buffer);
    while (size) {
        uint chunkBytes = format.byteLength - offset;
        if (size <= chunkBytes)
            chunkBytes = size;
        if (chunkBytes) {
            source->Seek(dataOffset + offset, IDSStream::SeekFromStart);
            source->ReadBytes(destination, chunkBytes);
            offset += chunkBytes;
            destination += chunkBytes;
            size -= chunkBytes;
        }
        if (offset >= format.byteLength)
            offset = 0;
    }
}

void CDSWav::Preload() {
    if (source->GetOwner()->GetObjectClassTable()->id == CDSEasyMemStream::ClassId)
        return;

    if (!directSound->HasAudioDevice())
        return;

    source.Reset(source->CreateFromSlice(dataOffset, format.byteLength));
    dataOffset = 0;
}

DS_IMPLEMENT_CLASS(CDSWavStream, CDSWav);
DS_IMPLEMENT_INTERFACE(CDSWavStream, IDSStreamable, streamableLink);
DS_IMPLEMENT_INTERFACE(CDSWavStream, IDSResource, resourceLink);

void CDSWavStream::Serialize(IDSStream* stream) {
    stream->WriteValue(format);
    source->Seek(dataOffset, IDSStream::SeekFromStart);
    stream->CopyFrom(source, format.byteLength);
}

void CDSWavStream::Deserialize(IDSStream* stream) {
    stream->ReadValue(format);
    dataOffset = stream->TellPosition();
    stream->AddRef();
    source.Reset(stream);
}
