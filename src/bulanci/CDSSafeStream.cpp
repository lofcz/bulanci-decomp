#include "CDSSafeStream.h"

// !PROLOGUE BEGIN
#include "CDSSafeStreamInfo.h"
#include "CDSClassRegistry.h"
#include "_Globals.h"

extern "C" __declspec(dllimport) DWORD __stdcall GetCurrentThreadId();
// !PROLOGUE END

// !FUNC 0x0047dcd0 BEGIN
ClassRegEntry safeStreamClass(CDSSafeStream::ClassId, &objectClass, CDSSafeStream::CreateObject);
// !FUNC 0x0047dcd0 END

// !FUNC 0x0047ee20 BEGIN
// !FUNC 0x0047ee20 END

// !FUNC 0x0047dd00 BEGIN
CDSInterfaceLink safeStreamInterface(&safeStreamClass, &streamInterface,
    CastClassInterface<CDSSafeStream, IDSStream>);
// !FUNC 0x0047dd00 END

// !FUNC 0x0047ee30 BEGIN
// !FUNC 0x0047ee30 END

// !FUNC 0x0047dd30 BEGIN
CDSInterfaceLink safeStreamReferenced(&safeStreamClass, &referencedInterface,
    CastClassInterface<CDSSafeStream, IDSReferenced>);
// !FUNC 0x0047dd30 END

// !FUNC 0x0047ee40 BEGIN
// !FUNC 0x0047ee40 END

// !FUNC 0x0047dd60 BEGIN
CDSInterfaceLink safeStreamClonable(&safeStreamClass, &clonableInterface,
    CastClassInterface<CDSSafeStream, IDSClonable>);
// !FUNC 0x0047dd60 END

// !FUNC 0x0047ee50 BEGIN
// !FUNC 0x0047ee50 END

// !FUNC 0x004470a0 BEGIN
void* CDSSafeStream::CreateObject() {
    return new CDSSafeStream;
}
// !FUNC 0x004470a0 END

// !FUNC 0x00433ab0 BEGIN
CDSSafeStream::CDSSafeStream(IDSStream* stream) {
    RegisterThreadSlice(stream);
}
// !FUNC 0x00433ab0 END

// !FUNC 0x00433b60 BEGIN
ClassRegEntry* CDSSafeStream::GetObjectClassTable() {
    return &safeStreamClass;
}
// !FUNC 0x00433b60 END

// !FUNC 0x00433b70 BEGIN
void CDSSafeStream::Close() {
    ClearThreadSlices();
    flags = Closed;
}
// !FUNC 0x00433b70 END

// !FUNC 0x00433b90 BEGIN
// !FUNC 0x00433b90 END

// !FUNC 0x00433ba0 BEGIN
// !FUNC 0x00433ba0 END

// !FUNC 0x00433bb0 BEGIN
// !FUNC 0x00433bb0 END

// !FUNC 0x00433bc0 BEGIN
CDSSafeStream::~CDSSafeStream() {
    ClearThreadSlices();
}
// !FUNC 0x00433bc0 END

// !FUNC 0x00433c90 BEGIN
// !FUNC 0x00433c90 END

// !FUNC 0x00433d70 BEGIN
// !FUNC 0x00433d70 END

// !FUNC 0x00446c00 BEGIN
void CDSSafeStream::WriteBytes(const void*, uint) {
    RaiseUnsupportedOperation(WriteError);
}
// !FUNC 0x00446c00 END

// !FUNC 0x00446c10 BEGIN
void CDSSafeStream::Flush() {
    RaiseUnsupportedOperation(FlushError);
}
// !FUNC 0x00446c10 END

// !FUNC 0x00446c20 BEGIN
void CDSSafeStream::SetSize(longlong) {
    RaiseUnsupportedOperation(SizeError);
}
// !FUNC 0x00446c20 END

// !FUNC 0x00446c30 BEGIN
void CDSSafeStream::ClearThreadSlices() {
    CDSLockGuard lock(&criticalSection);
    threadSlices.ClearChildren(true);
    name.Clear();
}
// !FUNC 0x00446c30 END

// !FUNC 0x00446ca0 BEGIN
CDSObject* CDSSafeStream::Clone() {
    IDSReferenced::AddRef();
    return this;
}
// !FUNC 0x00446ca0 END

// !FUNC 0x00446d30 BEGIN
CDSSafeStream::CDSSafeStream() {}
// !FUNC 0x00446d30 END

// !FUNC 0x00446d90 BEGIN
IDSStream* CDSSafeStream::GetThreadSlice() {
    CDSLockGuard lock(&criticalSection);
    DWORD threadId = GetCurrentThreadId();
    CDSSafeStreamInfo* slice = static_cast<CDSSafeStreamInfo*>(threadSlices.GetFirst());
    if (!slice)
        _Globals::RaiseStreamException(ClosedError, this);

    while (slice) {
        if (slice->threadId == threadId)
            return slice->source;
        slice = static_cast<CDSSafeStreamInfo*>(threadSlices.GetNext(slice));
    }

    slice = static_cast<CDSSafeStreamInfo*>(threadSlices.GetFirst());
    IDSClonable* clonable = static_cast<IDSClonable*>(
        slice->source->GetOwner()->CheckedCast(IDSClonable::InterfaceId));
    IDSStream* stream = static_cast<IDSStream*>(clonable->Clone()->CheckedCast(IDSStream::InterfaceId));
    threadSlices.Append(new CDSSafeStreamInfo(threadId, stream));
    return stream;
}
// !FUNC 0x00446d90 END

// !FUNC 0x00446ea0 BEGIN
void CDSSafeStream::RegisterThreadSlice(IDSStream* stream) {
    CDSLockGuard lock(&criticalSection);
    ClearThreadSlices();
    name = stream->GetStreamName();
    stream->AddRef();
    threadSlices.Append(new CDSSafeStreamInfo(GetCurrentThreadId(), stream));
    flags = Read;
}
// !FUNC 0x00446ea0 END

// !FUNC 0x00446f90 BEGIN
void CDSSafeStream::ReadBytes(void* buffer, uint size) {
    GetThreadSlice()->ReadBytes(buffer, size);
}
// !FUNC 0x00446f90 END

// !FUNC 0x00446fb0 BEGIN
void CDSSafeStream::Seek(longlong offset, int origin) {
    GetThreadSlice()->Seek(offset, origin);
}
// !FUNC 0x00446fb0 END

// !FUNC 0x00446fe0 BEGIN
longlong CDSSafeStream::TellPosition() {
    return GetThreadSlice()->TellPosition();
}
// !FUNC 0x00446fe0 END

// !FUNC 0x00447000 BEGIN
longlong CDSSafeStream::GetSize() {
    return GetThreadSlice()->GetSize();
}
// !FUNC 0x00447000 END

// !FUNC 0x00447020 BEGIN
CDsString CDSSafeStream::GetStreamName() {
    return name;
}
// !FUNC 0x00447020 END
