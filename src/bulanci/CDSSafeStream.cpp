#include "CDSSafeStream.h"
#include "CDSSafeStreamInfo.h"
#include "CDSClassRegistry.h"
#include "_Globals.h"

extern "C" __declspec(dllimport) DWORD __stdcall GetCurrentThreadId();

ClassRegEntry safeStreamClass(CDSSafeStream::ClassId, &objectClass, CDSSafeStream::CreateObject);

CDSInterfaceLink safeStreamInterface(&safeStreamClass, &streamInterface,
    CastClassInterface<CDSSafeStream, IDSStream>);

CDSInterfaceLink safeStreamReferenced(&safeStreamClass, &referencedInterface,
    CastClassInterface<CDSSafeStream, IDSReferenced>);

CDSInterfaceLink safeStreamClonable(&safeStreamClass, &clonableInterface,
    CastClassInterface<CDSSafeStream, IDSClonable>);

void* CDSSafeStream::CreateObject() {
    return new CDSSafeStream;
}

CDSSafeStream::CDSSafeStream(IDSStream* stream) {
    RegisterThreadSlice(stream);
}

ClassRegEntry* CDSSafeStream::GetObjectClassTable() {
    return &safeStreamClass;
}

void CDSSafeStream::Close() {
    ClearThreadSlices();
    flags = Closed;
}

CDSSafeStream::~CDSSafeStream() {
    ClearThreadSlices();
}

void CDSSafeStream::WriteBytes(const void*, uint) {
    RaiseUnsupportedOperation(WriteError);
}

void CDSSafeStream::Flush() {
    RaiseUnsupportedOperation(FlushError);
}

void CDSSafeStream::SetSize(longlong) {
    RaiseUnsupportedOperation(SizeError);
}

void CDSSafeStream::ClearThreadSlices() {
    CDSLockGuard lock(&criticalSection);
    threadSlices.ClearChildren(true);
    name.Clear();
}

CDSObject* CDSSafeStream::Clone() {
    IDSReferenced::AddRef();
    return this;
}

CDSSafeStream::CDSSafeStream() {}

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

void CDSSafeStream::RegisterThreadSlice(IDSStream* stream) {
    CDSLockGuard lock(&criticalSection);
    ClearThreadSlices();
    name = stream->GetStreamName();
    stream->AddRef();
    threadSlices.Append(new CDSSafeStreamInfo(GetCurrentThreadId(), stream));
    flags = Read;
}

void CDSSafeStream::ReadBytes(void* buffer, uint size) {
    GetThreadSlice()->ReadBytes(buffer, size);
}

void CDSSafeStream::Seek(longlong offset, int origin) {
    GetThreadSlice()->Seek(offset, origin);
}

longlong CDSSafeStream::TellPosition() {
    return GetThreadSlice()->TellPosition();
}

longlong CDSSafeStream::GetSize() {
    return GetThreadSlice()->GetSize();
}

CDsString CDSSafeStream::GetStreamName() {
    return name;
}
