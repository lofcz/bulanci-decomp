#include "CDSMpxStream.h"

ClassRegEntry mpxStreamClass(CDSMpxStream::ClassId, &mpxClass, CDSMpxStream::CreateObject);

CDSInterfaceLink mpxStreamStreamable(&mpxStreamClass, &streamableInterface,
    CastClassInterface<CDSMpxStream, IDSStreamable>);

CDSInterfaceLink mpxStreamResource(&mpxStreamClass, &resourceInterface,
    CastClassInterface<CDSMpxStream, IDSResource>);

ClassRegEntry* CDSMpxStream::GetObjectClassTable() {
    return &mpxStreamClass;
}

void* __cdecl CDSMpxStream::CreateObject() {
    return new CDSMpxStream;
}

void CDSMpxStream::Serialize(IDSStream* stream) {
    stream->WriteBytes(&encodedBytes, sizeof(encodedBytes));
    stream->WriteBytes(&format, sizeof(format));
    source->Seek(dataOffset, IDSStream::SeekFromStart);
    stream->CopyBulk64(source, encodedBytes);
}

void CDSMpxStream::Deserialize(IDSStream* stream) {
    stream->ReadBytes(&encodedBytes, sizeof(encodedBytes));
    stream->ReadBytes(&format, sizeof(format));
    dataOffset = stream->TellPosition();
    stream->AddRef();
    source.Reset(stream);
}
