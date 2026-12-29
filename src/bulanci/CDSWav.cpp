#include "CDSWav.h"
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
#include "CDSEasyMemStream.h"
#include "CDSWavStream.h"
#include "IDSStream.h"

ClassRegEntry wavClass(CDSWav::ClassId, &objectClass, CDSWav::CreateObject);

CDSInterfaceLink wavAudioSource(&wavClass, &audioSourceInterface,
    CastClassInterface<CDSWav, IDSAudioSource>);

CDSInterfaceLink wavReferenced(&wavClass, &referencedInterface,
    CastClassInterface<CDSWav, IDSReferenced>);

void* CDSWav::CreateObject() {
    return new CDSWav;
}

ClassRegEntry* CDSWav::GetObjectClassTable() {
    return &wavClass;
}

void CDSWav::ReleaseObject() {
    ReleaseRef();
}

void* CDSWav::Open() {
    return 0;
}

void CDSWav::Read(void** handle, void* buffer, uint size) {
    if (!buffer)
        return;
    uint& offset = ByteOffset(handle);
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

void CDSWav::GetSourceInfo() {
    if (source->GetOwner()->GetObjectClassTable()->id == CDSEasyMemStream::ClassId)
        return;

    if (!currentSound->HasAudioDevice())
        return;

    source.Reset(source->CreateFromSlice(dataOffset, format.byteLength));
    dataOffset = 0;
}

ClassRegEntry wavStreamClass(CDSWavStream::ClassId, &wavClass, CDSWavStream::CreateObject);

CDSInterfaceLink wavStreamableLink(&wavStreamClass, &streamableInterface,
    CastClassInterface<CDSWavStream, IDSStreamable>);

CDSInterfaceLink wavResourceLink(&wavStreamClass, &resourceInterface,
    CastClassInterface<CDSWavStream, IDSResource>);

ClassRegEntry* CDSWavStream::GetObjectClassTable() {
    return &wavStreamClass;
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
