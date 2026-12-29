#include "CDSStreams.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDSFilterStream::classInfo(ClassId, &CDSObject::classInfo,
    CreateObject);

CDSInterfaceLink filterStreamReferenced(&CDSFilterStream::classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSFilterStream, IDSReferenced>);

CDSInterfaceLink filterStreamInterface(&CDSFilterStream::classInfo, &IDSStream::interfaceInfo,
    CastClassInterface<CDSFilterStream, IDSStream>);

CDSInterfaceLink filterStreamClonable(&CDSFilterStream::classInfo, &IDSClonable::interfaceInfo,
    CastClassInterface<CDSFilterStream, IDSClonable>);

void CDSFilterStream::Flush() {
    source->Flush();
}

longlong CDSFilterStream::GetSize() {
    longlong size = source->GetSize();
    if (endOffset >= 0 && size > endOffset)
        size = endOffset;
    return size - startOffset;
}

ClassRegEntry* CDSFilterStream::GetObjectClassTable() {
    return &classInfo;
}

longlong CDSFilterStream::TellPosition() {
    return sourcePosition - startOffset;
}

CDsString CDSFilterStream::GetStreamName() {
    return source->GetStreamName();
}

void CDSFilterStream::ReleaseInnerStream() {
    source.Clear();
}

void* CDSFilterStream::CreateObject() {
    return new CDSFilterStream;
}

CDSFilterStream::~CDSFilterStream() {
    ReleaseInnerStream();
}

void CDSFilterStream::Close() {
    ReleaseInnerStream();
    flags = Closed;
}

void CDSFilterStream::BindSource(IDSStream* stream, longlong start, longlong end) {
    stream->AddRef();
    source.Reset(stream);
    startOffset = start;
    sourcePosition = start;
    endOffset = end;
    flags = source->flags;
    source->Seek(startOffset, SeekFromStart);
}

CDSFilterStream::CDSFilterStream(IDSStream* stream, longlong start, longlong end) {
    BindSource(stream, start, end);
}

CDSObject* CDSFilterStream::Clone() {
    IDSClonable* clonable = source->GetOwnerAs<IDSClonable>();
    CDSObject* clone = clonable->Clone();
    CDSStreamRef copy(clone, IDSStream::interfaceInfo);
    CDSFilterStream* filter = new CDSFilterStream(copy, startOffset, endOffset);
    copy.Detach();
    return filter;
}
