#include "CDSMpxStream.h"

// !FUNC 0x0047cec0 BEGIN
ClassRegEntry mpxStreamClass(CDSMpxStream::ClassId, &mpxClass, CDSMpxStream::CreateObject);
// !FUNC 0x0047cec0 END

// !FUNC 0x0047e900 BEGIN
// !FUNC 0x0047e900 END

// !FUNC 0x0047cef0 BEGIN
CDSInterfaceLink mpxStreamStreamable(&mpxStreamClass, &streamableInterface,
    CastClassInterface<CDSMpxStream, IDSStreamable>);
// !FUNC 0x0047cef0 END

// !FUNC 0x0047e910 BEGIN
// !FUNC 0x0047e910 END

// !FUNC 0x0047cf20 BEGIN
CDSInterfaceLink mpxStreamResource(&mpxStreamClass, &resourceInterface,
    CastClassInterface<CDSMpxStream, IDSResource>);
// !FUNC 0x0047cf20 END

// !FUNC 0x0047e920 BEGIN
// !FUNC 0x0047e920 END

// !FUNC 0x00432fe0 BEGIN
ClassRegEntry* CDSMpxStream::GetObjectClassTable() {
    return &mpxStreamClass;
}
// !FUNC 0x00432fe0 END

// !FUNC 0x00432ff0 BEGIN
// !FUNC 0x00432ff0 END

// !FUNC 0x00433000 BEGIN
// !FUNC 0x00433000 END

// !FUNC 0x00433020 BEGIN
// !FUNC 0x00433020 END

// !FUNC 0x00433030 BEGIN
// !FUNC 0x00433030 END

// !FUNC 0x00433080 BEGIN
// !FUNC 0x00433080 END

// !FUNC 0x00433090 BEGIN
// !FUNC 0x00433090 END

// !FUNC 0x004330b0 BEGIN
// !FUNC 0x004330b0 END

// !FUNC 0x00433160 BEGIN
// !FUNC 0x00433160 END

// !FUNC 0x00433110 BEGIN
void* __cdecl CDSMpxStream::CreateObject() {
    return new CDSMpxStream;
}
// !FUNC 0x00433110 END

// !FUNC 0x00432eb0 BEGIN
void CDSMpxStream::Serialize(IDSStream* stream) {
    stream->WriteBytes(&encodedBytes, sizeof(encodedBytes));
    stream->WriteBytes(&format, sizeof(format));
    source->Seek(dataOffset, IDSStream::SeekFromStart);
    stream->CopyBulk64(source, encodedBytes);
}
// !FUNC 0x00432eb0 END

// !FUNC 0x00433180 BEGIN
void CDSMpxStream::Deserialize(IDSStream* stream) {
    stream->ReadBytes(&encodedBytes, sizeof(encodedBytes));
    stream->ReadBytes(&format, sizeof(format));
    dataOffset = stream->TellPosition();
    stream->AddRef();
    source.Reset(stream);
}
// !FUNC 0x00433180 END
