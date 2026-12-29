#include "CDSMpxStream.h"

DS_IMPLEMENT_CLASS(CDSMpxStream, CDSMpx);
DS_IMPLEMENT_INTERFACE(CDSMpxStream, IDSStreamable, streamableLink);
DS_IMPLEMENT_INTERFACE(CDSMpxStream, IDSResource, resourceLink);

void CDSMpxStream::Serialize(IDSStream* stream) {
    stream->WriteValue(encodedBytes);
    stream->WriteValue(format);
    source->Seek(dataOffset, IDSStream::SeekFromStart);
    stream->CopyFrom(source, encodedBytes);
}

void CDSMpxStream::Deserialize(IDSStream* stream) {
    stream->ReadValue(encodedBytes);
    stream->ReadValue(format);
    dataOffset = stream->TellPosition();
    stream->AddRef();
    source.Reset(stream);
}
