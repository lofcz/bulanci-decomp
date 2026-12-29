#include "CDSMpxStream.h"

ClassRegEntry CDSMpxStream::classInfo(ClassId, &CDSMpx::classInfo, CreateObject);

CDSInterfaceLink CDSMpxStream::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSMpxStream, IDSStreamable>);

CDSInterfaceLink CDSMpxStream::resourceLink(&classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CDSMpxStream, IDSResource>);

ClassRegEntry* CDSMpxStream::GetObjectClassTable() {
    return &classInfo;
}

void* __cdecl CDSMpxStream::CreateObject() {
    return new CDSMpxStream;
}

void CDSMpxStream::Serialize(IDSStream* stream) {
    stream->WriteValue(encodedBytes);
    stream->WriteValue(format);
    source->Seek(dataOffset, IDSStream::SeekFromStart);
    stream->CopyBulk64(source, encodedBytes);
}

void CDSMpxStream::Deserialize(IDSStream* stream) {
    stream->ReadValue(encodedBytes);
    stream->ReadValue(format);
    dataOffset = stream->TellPosition();
    stream->AddRef();
    source.Reset(stream);
}
