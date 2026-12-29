#include "CDSStreams.h"
#include "GameText.h"
#include "CDSClassRegistry.h"
#include "CDSSimpleException.h"
#include <string.h>

ClassRegEntry CDSEasyMemStream::classInfo(ClassId, &CDSObject::classInfo,
    CreateObject);

CDSInterfaceLink memoryStreamReferenced(&CDSEasyMemStream::classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSEasyMemStream, IDSReferenced>);

CDSInterfaceLink memoryStreamInterface(&CDSEasyMemStream::classInfo, &IDSStream::interfaceInfo,
    CastClassInterface<CDSEasyMemStream, IDSStream>);

CDSEasyMemStream::CDSEasyMemStream(int initialCapacity, int growthStep) {
    InitBackingBuffer(initialCapacity, growthStep);
}

ClassRegEntry* CDSEasyMemStream::GetObjectClassTable() {
    return &classInfo;
}

void CDSEasyMemStream::Close() {
    ReleaseBackingBuffer();
    flags = Closed;
}

longlong CDSEasyMemStream::GetSize() {
    return size;
}

longlong CDSEasyMemStream::TellPosition() {
    return position;
}

CDSEasyMemStream::~CDSEasyMemStream() {
    ReleaseBackingBuffer();
}

void CDSEasyMemStream::ReleaseBackingBuffer() {
    buffer.clear();
}

void CDSEasyMemStream::EnsureCapacity(int required) {
    if (required <= capacity)
        return;
    if (growth == FixedCapacity)
        CDSSimpleException::Throw(
            CDSSimpleException::QueueOverflow, GameText::QueueOverflow);
    int newCapacity = (required + growth - 1) / growth * growth;
    if (!bufferStart) {
        buffer.resize(newCapacity);
        capacity = newCapacity;
    } else {
        CDSHeapBuffer replacement(newCapacity);
        int newStart = bufferStart + (newCapacity - capacity);
        if (size) {
            int wrappedBytes = bufferStart + size - capacity;
            int remaining = size;
            if (wrappedBytes > 0) {
                memcpy(replacement.get(), buffer.get(), wrappedBytes);
                remaining -= wrappedBytes;
            }
            memcpy(&replacement[newStart], &buffer[bufferStart], remaining);
        }
        bufferStart = newStart;
        capacity = newCapacity;
        buffer.take(replacement);
    }
}

CDsString CDSEasyMemStream::GetStreamName() {
    return CDsString(L"EasyMemoryStream");
}

void* CDSEasyMemStream::CreateObject() {
    return new CDSEasyMemStream;
}

void CDSEasyMemStream::InitBackingBuffer(int initialCapacity, int growthStep) {
    buffer.allocate(initialCapacity);
    capacity = initialCapacity;
    position = size = 0;
    bufferStart = 0;
    growth = growthStep;
    flags = Read | Write | Temporary;
}
