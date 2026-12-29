#include "CDSStreams.h"
#include "CDSClassRegistry.h"
#include "CDSException.h"
#include "CDSMemQueue.h"
#include "CDSStreamException.h"
#include <string.h>

ClassRegEntry CDSQueueStream::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSQueueStream::streamLink(&classInfo, &IDSStream::interfaceInfo,
    CastClassInterface<CDSQueueStream, IDSStream>);

CDSInterfaceLink CDSQueueStream::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSQueueStream, IDSReferenced>);

void* CDSQueueStream::CreateObject() {
    return new CDSQueueStream;
}

CDSQueueStream::CDSQueueStream(CDSMemQueue* source, int size, int offset) : queue(0) {
    AttachQueue(source, size, offset);
}

void CDSQueueStream::AttachQueue(CDSMemQueue* source, int size, int offset) {
    Close();
    queue = source;
    queue->Lock();
    try {
        if (size + offset > queue->used)
            CDSStreamException::Throw(OpenError, this);
        length = size;
        startOffset = offset;
        position = 0;
        flags = Read | Write | Temporary;
    } catch (CDSException*) {
        Close();
        throw;
    }
}

ClassRegEntry* CDSQueueStream::GetObjectClassTable() {
    return &classInfo;
}

CDSQueueStream::~CDSQueueStream() {
    DetachQueue();
}

void CDSQueueStream::DetachQueue() {
    if (queue) {
        queue->Unlock();
        queue = 0;
    }
}

void CDSQueueStream::ReleaseObject() {
    ReleaseRef();
}

LONGLONG CDSQueueStream::GetSize() {
    if (!queue)
        CDSStreamException::Throw(ClosedError, this);
    return length;
}

LONGLONG CDSQueueStream::TellPosition() {
    if (!queue)
        CDSStreamException::Throw(ClosedError, this);
    return position;
}

void CDSQueueStream::SetSize(LONGLONG size) {
    if (!queue)
        CDSStreamException::Throw(ClosedError, this);
    if (size == UseCurrentPosition)
        size = position;
    int newLength = static_cast<int>(size);
    if (startOffset + newLength > queue->used)
        CDSStreamException::Throw(SizeError, this);
    length = newLength;
    if (position > length)
        position = length;
}

void CDSQueueStream::Seek(LONGLONG offset, int origin) {
    if (!queue)
        CDSStreamException::Throw(ClosedError, this);
    int distance = static_cast<int>(offset);
    int target;
    switch (origin) {
    case SeekFromCurrent:
        target = position + distance;
        break;
    case SeekFromEnd:
        target = length - distance;
        break;
    default:
        target = distance;
        break;
    }
    if (target < 0 || target > length)
        CDSStreamException::Throw(SeekError, this);
    position = target;
}

void CDSQueueStream::ReadBytes(void* buffer, uint size) {
    if (!queue)
        CDSStreamException::Throw(ClosedError, this);
    if (position + static_cast<int>(size) > length)
        CDSStreamException::Throw(ReadError, this);
    int index = queue->readIndex + startOffset + position;
    if (index >= queue->capacity)
        index -= queue->capacity;
    uchar* cursor = static_cast<uchar*>(buffer);
    position += size;
    while (size) {
        uint contiguous = queue->capacity - index;
        uint chunk = size > contiguous ? contiguous : size;
        memcpy(cursor, &queue->buffer[index], chunk);
        cursor += chunk;
        index += chunk;
        size -= chunk;
        if (index == queue->capacity)
            index = 0;
    }
}

void CDSQueueStream::WriteBytes(const void* buffer, uint size) {
    if (!queue)
        CDSStreamException::Throw(ClosedError, this);
    if (position + static_cast<int>(size) > length)
        CDSStreamException::Throw(WriteError, this);
    int index = queue->readIndex + startOffset + position;
    if (index >= queue->capacity)
        index -= queue->capacity;
    const uchar* cursor = static_cast<const uchar*>(buffer);
    position += size;
    while (size) {
        uint contiguous = queue->capacity - index;
        uint chunk = size > contiguous ? contiguous : size;
        memcpy(&queue->buffer[index], cursor, chunk);
        cursor += chunk;
        index += chunk;
        size -= chunk;
        if (index == queue->capacity)
            index = 0;
    }
}

CDsString CDSQueueStream::GetStreamName() {
    return CDsString(L"QueueStream");
}
