#include "CDSWav.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
#include "CDSEasyMemStream.h"
#include "CDSWavStream.h"
#include "IDSStream.h"
// !PROLOGUE END

// !FUNC 0x0047d950 BEGIN
ClassRegEntry wavClass(CDSWav::ClassId, &objectClass, CDSWav::CreateObject);
// !FUNC 0x0047d950 END

// !FUNC 0x0047ecf0 BEGIN
// !FUNC 0x0047ecf0 END

// !FUNC 0x0047d980 BEGIN
CDSInterfaceLink wavAudioSource(&wavClass, &audioSourceInterface,
    CastClassInterface<CDSWav, IDSAudioSource>);
// !FUNC 0x0047d980 END

// !FUNC 0x0047ed00 BEGIN
// !FUNC 0x0047ed00 END

// !FUNC 0x0047d9b0 BEGIN
CDSInterfaceLink wavReferenced(&wavClass, &referencedInterface,
    CastClassInterface<CDSWav, IDSReferenced>);
// !FUNC 0x0047d9b0 END

// !FUNC 0x0047ed10 BEGIN
// !FUNC 0x0047ed10 END

// !FUNC 0x0043b9f0 BEGIN
void* CDSWav::CreateObject() {
    return new CDSWav;
}
// !FUNC 0x0043b9f0 END

// !FUNC 0x0041a520 BEGIN
ClassRegEntry* CDSWav::GetObjectClassTable() {
    return &wavClass;
}
// !FUNC 0x0041a520 END

// !FUNC 0x00433040 BEGIN
void CDSWav::ReleaseObject() {
    ReleaseRef();
}
// !FUNC 0x00433040 END

// !FUNC 0x0043b950 BEGIN
void* CDSWav::Open() {
    return 0;
}
// !FUNC 0x0043b950 END

// !FUNC 0x0043b960 BEGIN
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
// !FUNC 0x0043b960 END

// !FUNC 0x0043ba30 BEGIN
void CDSWav::GetSourceInfo() {
    if (source->GetOwner()->GetObjectClassTable()->id == CDSEasyMemStream::ClassId)
        return;

    if (!currentSound->HasAudioDevice())
        return;

    source.Reset(source->CreateFromSlice(dataOffset, format.byteLength));
    dataOffset = 0;
}
// !FUNC 0x0043ba30 END

// !FUNC 0x0047d9e0 BEGIN
ClassRegEntry wavStreamClass(CDSWavStream::ClassId, &wavClass, CDSWavStream::CreateObject);
// !FUNC 0x0047d9e0 END

// !FUNC 0x0047ed20 BEGIN
// !FUNC 0x0047ed20 END

// !FUNC 0x0047da10 BEGIN
CDSInterfaceLink wavStreamableLink(&wavStreamClass, &streamableInterface,
    CastClassInterface<CDSWavStream, IDSStreamable>);
// !FUNC 0x0047da10 END

// !FUNC 0x0047ed30 BEGIN
// !FUNC 0x0047ed30 END

// !FUNC 0x0047da40 BEGIN
CDSInterfaceLink wavResourceLink(&wavStreamClass, &resourceInterface,
    CastClassInterface<CDSWavStream, IDSResource>);
// !FUNC 0x0047da40 END

// !FUNC 0x0047ed40 BEGIN
// !FUNC 0x0047ed40 END

// !FUNC 0x0043baa0 BEGIN
// !FUNC 0x0043baa0 END

// !FUNC 0x0041a5c0 BEGIN
ClassRegEntry* CDSWavStream::GetObjectClassTable() {
    return &wavStreamClass;
}
// !FUNC 0x0041a5c0 END

// !FUNC 0x0041a5d0 BEGIN
// !FUNC 0x0041a5d0 END

// !FUNC 0x0041a5e0 BEGIN
// !FUNC 0x0041a5e0 END

// !FUNC 0x0041a5f0 BEGIN
// !FUNC 0x0041a5f0 END

// !FUNC 0x0041a600 BEGIN
// !FUNC 0x0041a600 END

// !FUNC 0x0041a610 BEGIN
// !FUNC 0x0041a610 END

// !FUNC 0x0041a620 BEGIN
// !FUNC 0x0041a620 END

// !FUNC 0x0041a630 BEGIN
// !FUNC 0x0041a630 END

// !FUNC 0x0041a640 BEGIN
// !FUNC 0x0041a640 END

// !FUNC 0x0041bc00 BEGIN
// !FUNC 0x0041bc00 END

// !FUNC 0x00428dd0 BEGIN
// !FUNC 0x00428dd0 END

// !FUNC 0x0043bab0 BEGIN
void CDSWavStream::Serialize(IDSStream* stream) {
    stream->WriteBytes(&format, sizeof(format));
    source->Seek(dataOffset, IDSStream::SeekFromStart);
    stream->CopyBulk64(source, format.byteLength);
}
// !FUNC 0x0043bab0 END

// !FUNC 0x0043bb00 BEGIN
void* CDSWavStream::CreateObject() {
    return new CDSWavStream;
}
// !FUNC 0x0043bb00 END

// !FUNC 0x0043bb50 BEGIN
void CDSWavStream::Deserialize(IDSStream* stream) {
    stream->ReadBytes(&format, sizeof(format));
    dataOffset = stream->TellPosition();
    stream->AddRef();
    source.Reset(stream);
}
// !FUNC 0x0043bb50 END

// !FUNC 0x0041a530 BEGIN
// !FUNC 0x0041a530 END

// !FUNC 0x0041a540 BEGIN
// !FUNC 0x0041a540 END

// !FUNC 0x0041a550 BEGIN
// !FUNC 0x0041a550 END

// !FUNC 0x0041bbe0 BEGIN
// !FUNC 0x0041bbe0 END

// !FUNC 0x00433070 BEGIN
// !FUNC 0x00433070 END

// !FUNC 0x004330a0 BEGIN
// !FUNC 0x004330a0 END
