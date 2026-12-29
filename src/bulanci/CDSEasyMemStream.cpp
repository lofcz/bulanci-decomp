#include "CDSStreams.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSSimpleException.h"
#include <string.h>
// !PROLOGUE END

// !FUNC 0x0047cb00 BEGIN
ClassRegEntry memoryStreamClass(CDSEasyMemStream::ClassId, &DAT_004b7bfc, CDSEasyMemStream::CreateObject);
// !FUNC 0x0047cb00 END

// !FUNC 0x0047e7c0 BEGIN
// !FUNC 0x0047e7c0 END

// !FUNC 0x0047cb30 BEGIN
CDSInterfaceLink memoryStreamReferenced(&memoryStreamClass, &DAT_004b7c20,
    CastClassInterface<CDSEasyMemStream, IDSReferenced>);
// !FUNC 0x0047cb30 END

// !FUNC 0x0047e7d0 BEGIN
// !FUNC 0x0047e7d0 END

// !FUNC 0x0047cb60 BEGIN
CDSInterfaceLink memoryStreamInterface(&memoryStreamClass, &DAT_004b7ce0,
    CastClassInterface<CDSEasyMemStream, IDSStream>);
// !FUNC 0x0047cb60 END

// !FUNC 0x0047e7e0 BEGIN
// !FUNC 0x0047e7e0 END

// !FUNC 0x00409170 BEGIN
CDSEasyMemStream::CDSEasyMemStream(int initialCapacity, int growthStep) {
    CDSEasyMemStream_InitBackingBuffer(initialCapacity, growthStep);
}
// !FUNC 0x00409170 END

// !FUNC 0x004091f0 BEGIN
ClassRegEntry* CDSEasyMemStream::GetObjectClassTable() {
    return &memoryStreamClass;
}
// !FUNC 0x004091f0 END

// !FUNC 0x00409200 BEGIN
void CDSEasyMemStream::Close() {
    ReleaseBackingBuffer();
    flags = Closed;
}
// !FUNC 0x00409200 END

// !FUNC 0x00409220 BEGIN
longlong CDSEasyMemStream::GetSize() {
    return size;
}
// !FUNC 0x00409220 END

// !FUNC 0x00409230 BEGIN
longlong CDSEasyMemStream::TellPosition() {
    return position;
}
// !FUNC 0x00409230 END

// !FUNC 0x00409240 BEGIN
// !FUNC 0x00409240 END

// !FUNC 0x00409250 BEGIN
// !FUNC 0x00409250 END

// !FUNC 0x00409270 BEGIN
CDSEasyMemStream::~CDSEasyMemStream() {
    ReleaseBackingBuffer();
}
// !FUNC 0x00409270 END

// !FUNC 0x004092f0 BEGIN
// !FUNC 0x004092f0 END

// !FUNC 0x004306c0 BEGIN
void CDSEasyMemStream::ReleaseBackingBuffer() {
    buffer.clear();
}
// !FUNC 0x004306c0 END

// !FUNC 0x004306e0 BEGIN
void CDSEasyMemStream::CDSEasyMemStream_EnsureCapacity(int required) {
    if (required <= capacity)
        return;
    if (!growth)
        CDSSimpleException::CDSSimpleException_Throw(
            CDSSimpleException::QueueOverflow, CDSSimpleException::Overflow);
    int newCapacity = (required + growth - 1) / growth * growth;
    if (!start) {
        buffer.resize(newCapacity);
        capacity = newCapacity;
    } else {
        CDSHeapBuffer replacement(newCapacity);
        int newStart = start + (newCapacity - capacity);
        if (size) {
            int wrapped = start + size - capacity;
            int remaining = size;
            if (wrapped > 0) {
                memcpy(replacement.get(), buffer.get(), wrapped);
                remaining -= wrapped;
            }
            memcpy(replacement.data + newStart, buffer.data + start, remaining);
        }
        start = newStart;
        capacity = newCapacity;
        buffer.take(replacement);
    }
}
// !FUNC 0x004306e0 END

// !FUNC 0x00430a40 BEGIN
CDsString CDSEasyMemStream::GetStreamName() {
    return CDsString(L"EasyMemoryStream");
}
// !FUNC 0x00430a40 END

// !FUNC 0x00430c50 BEGIN
void* CDSEasyMemStream::CreateObject() {
    return new CDSEasyMemStream;
}
// !FUNC 0x00430c50 END

// !FUNC 0x00430d60 BEGIN
void CDSEasyMemStream::CDSEasyMemStream_InitBackingBuffer(int initialCapacity, int growthStep) {
    buffer.allocate(initialCapacity);
    capacity = initialCapacity;
    position = size = 0;
    start = 0;
    growth = growthStep;
    flags = Read | Write | Temporary;
}
// !FUNC 0x00430d60 END
