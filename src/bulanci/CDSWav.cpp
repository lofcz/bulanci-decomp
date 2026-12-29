#include "CDSView.h"
#include "CDSWav.h"
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
#include "CDSEasyMemStream.h"
#include "CDSWavStream.h"
#include "IDSStream.h"

ClassRegEntry CDSWav::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSWav::audioSourceLink(&classInfo, &IDSAudioSource::interfaceInfo,
    CastClassInterface<CDSWav, IDSAudioSource>);

CDSInterfaceLink CDSWav::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSWav, IDSReferenced>);

void* CDSWav::CreateObject() {
    return new CDSWav;
}

ClassRegEntry* CDSWav::GetObjectClassTable() {
    return &classInfo;
}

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

ClassRegEntry CDSWavStream::classInfo(ClassId, &CDSWav::classInfo, CreateObject);

CDSInterfaceLink CDSWavStream::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSWavStream, IDSStreamable>);

CDSInterfaceLink CDSWavStream::resourceLink(&classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CDSWavStream, IDSResource>);

ClassRegEntry* CDSWavStream::GetObjectClassTable() {
    return &classInfo;
}

void CDSWavStream::Serialize(IDSStream* stream) {
    stream->WriteBytes(&format, sizeof(format));
    source->Seek(dataOffset, IDSStream::SeekFromStart);
    stream->CopyBulk64(source, format.byteLength);
}

void* CDSWavStream::CreateObject() {
    return new CDSWavStream;
}

void CDSWavStream::Deserialize(IDSStream* stream) {
    stream->ReadBytes(&format, sizeof(format));
    dataOffset = stream->TellPosition();
    stream->AddRef();
    source.Reset(stream);
}
