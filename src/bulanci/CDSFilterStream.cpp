#include "CDSStreams.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
// !PROLOGUE END

// !FUNC 0x0047ca40 BEGIN
ClassRegEntry filterStreamClass(CDSFilterStream::ClassId, &objectClass,
    CDSFilterStream::CreateObject);
// !FUNC 0x0047ca40 END

// !FUNC 0x0047e780 BEGIN
// !FUNC 0x0047e780 END

// !FUNC 0x0047ca70 BEGIN
CDSInterfaceLink filterStreamReferenced(&filterStreamClass, &referencedInterface,
    CastClassInterface<CDSFilterStream, IDSReferenced>);
// !FUNC 0x0047ca70 END

// !FUNC 0x0047e790 BEGIN
// !FUNC 0x0047e790 END

// !FUNC 0x0047caa0 BEGIN
CDSInterfaceLink filterStreamInterface(&filterStreamClass, &streamInterface,
    CastClassInterface<CDSFilterStream, IDSStream>);
// !FUNC 0x0047caa0 END

// !FUNC 0x0047e7a0 BEGIN
// !FUNC 0x0047e7a0 END

// !FUNC 0x0047cad0 BEGIN
CDSInterfaceLink filterStreamClonable(&filterStreamClass, &clonableInterface,
    CastClassInterface<CDSFilterStream, IDSClonable>);
// !FUNC 0x0047cad0 END

// !FUNC 0x0047e7b0 BEGIN
// !FUNC 0x0047e7b0 END

// !FUNC 0x0042ff90 BEGIN
void CDSFilterStream::Flush() {
    source->Flush();
}
// !FUNC 0x0042ff90 END

// !FUNC 0x0042ffa0 BEGIN
longlong CDSFilterStream::GetSize() {
    longlong size = source->GetSize();
    if (endOffset >= 0 && size > endOffset)
        size = endOffset;
    return size - startOffset;
}
// !FUNC 0x0042ffa0 END

// !FUNC 0x00430080 BEGIN
ClassRegEntry* CDSFilterStream::GetObjectClassTable() {
    return &filterStreamClass;
}
// !FUNC 0x00430080 END

// !FUNC 0x00430090 BEGIN
longlong CDSFilterStream::TellPosition() {
    return sourcePosition - startOffset;
}
// !FUNC 0x00430090 END

// !FUNC 0x004300a0 BEGIN
// !FUNC 0x004300a0 END

// !FUNC 0x004300b0 BEGIN
// !FUNC 0x004300b0 END

// !FUNC 0x004300c0 BEGIN
// !FUNC 0x004300c0 END

// !FUNC 0x004300d0 BEGIN
CDsString CDSFilterStream::GetStreamName() {
    return source->GetStreamName();
}
// !FUNC 0x004300d0 END

// !FUNC 0x00430400 BEGIN
void CDSFilterStream::ReleaseInnerStream() {
    source.Clear();
}
// !FUNC 0x00430400 END

// !FUNC 0x00430b40 BEGIN
void* CDSFilterStream::CreateObject() {
    return new CDSFilterStream;
}
// !FUNC 0x00430b40 END

// !FUNC 0x00430b90 BEGIN
CDSFilterStream::~CDSFilterStream() {
    ReleaseInnerStream();
}
// !FUNC 0x00430b90 END

// !FUNC 0x00430c10 BEGIN
void CDSFilterStream::Close() {
    ReleaseInnerStream();
    flags = Closed;
}
// !FUNC 0x00430c10 END

// !FUNC 0x00430c30 BEGIN
// !FUNC 0x00430c30 END

// !FUNC 0x00430ca0 BEGIN
void CDSFilterStream::BindSource(IDSStream* stream, longlong start, longlong end) {
    stream->AddRef();
    source.Reset(stream);
    startOffset = start;
    sourcePosition = start;
    endOffset = end;
    flags = source->flags;
    source->Seek(startOffset, SeekFromStart);
}
// !FUNC 0x00430ca0 END

// !FUNC 0x00430dd0 BEGIN
CDSFilterStream::CDSFilterStream(IDSStream* stream, longlong start, longlong end) {
    BindSource(stream, start, end);
}
// !FUNC 0x00430dd0 END

// !FUNC 0x00430f40 BEGIN
CDSObject* CDSFilterStream::Clone() {
    IDSClonable* clonable = static_cast<IDSClonable*>(
        source->GetOwner()->CheckedCast(IDSClonable::InterfaceId));
    CDSObject* clone = clonable->Clone();
    CDSStreamRef copy(clone, streamInterface);
    CDSFilterStream* filter = new CDSFilterStream(copy, startOffset, endOffset);
    copy.Detach();
    return filter;
}
// !FUNC 0x00430f40 END
