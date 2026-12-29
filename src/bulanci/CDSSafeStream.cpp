#include "CDSSafeStream.h"
#include "CDSSafeStreamInfo.h"
#include "CDSClassRegistry.h"
#include "CDSStreamException.h"

DS_IMPLEMENT_CLASS(CDSSafeStream, CDSObject);
DS_IMPLEMENT_INTERFACE(CDSSafeStream, IDSStream, streamLink);
DS_IMPLEMENT_INTERFACE(CDSSafeStream, IDSReferenced, referencedLink);
DS_IMPLEMENT_INTERFACE(CDSSafeStream, IDSClonable, clonableLink);

CDSSafeStream::CDSSafeStream(IDSStream* stream) {
    RegisterThreadSlice(stream);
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

void CDSSafeStream::SetSize(LONGLONG) {
    RaiseUnsupportedOperation(SizeError);
}

void CDSSafeStream::ClearThreadSlices() {
    CDSLockGuard lock(&criticalSection);
    threadSlices.ClearChildren();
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
        CDSStreamException::ThrowLastError(ClosedError, this);

    while (slice) {
        if (slice->threadId == threadId)
            return slice->source;
        slice = static_cast<CDSSafeStreamInfo*>(threadSlices.GetNext(slice));
    }

    slice = static_cast<CDSSafeStreamInfo*>(threadSlices.GetFirst());
    IDSClonable* clonable = slice->source->GetOwnerAs<IDSClonable>();
    IDSStream* stream = clonable->CloneAs<IDSStream>();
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

void CDSSafeStream::Seek(LONGLONG offset, int origin) {
    GetThreadSlice()->Seek(offset, origin);
}

LONGLONG CDSSafeStream::TellPosition() {
    return GetThreadSlice()->TellPosition();
}

LONGLONG CDSSafeStream::GetSize() {
    return GetThreadSlice()->GetSize();
}

CDsString CDSSafeStream::GetStreamName() {
    return name;
}
