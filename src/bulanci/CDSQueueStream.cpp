#include "CDSStreams.h"
#include "CDSClassRegistry.h"
#include "CDSException.h"
#include "CDSMemQueue.h"
#include "_Globals.h"
#include <string.h>

ClassRegEntry queueStreamClass(CDSQueueStream::ClassId, &objectClass,
    CDSQueueStream::CreateObject);

CDSInterfaceLink queueStreamLink(&queueStreamClass, &streamInterface,
    CastClassInterface<CDSQueueStream, IDSStream>);

CDSInterfaceLink queueReferencedLink(&queueStreamClass, &referencedInterface,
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
            _Globals::ThrowStreamErrorNoReturn(OpenError, this, 0);
        length = size;
        origin = offset;
        position = 0;
        flags = Read | Write | Temporary;
    } catch (CDSException*) {
        Close();
        throw;
    }
}

ClassRegEntry* CDSQueueStream::GetObjectClassTable() {
    return &queueStreamClass;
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

longlong CDSQueueStream::GetSize() {
    if (!queue)
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    return length;
}

longlong CDSQueueStream::TellPosition() {
    if (!queue)
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    return position;
}

void CDSQueueStream::SetSize(longlong size) {
    if (!queue)
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    if (size == UseCurrentPosition)
        size = position;
    if (origin + static_cast<int>(size) > queue->used)
        _Globals::ThrowStreamErrorNoReturn(SizeError, this, 0);
    length = static_cast<int>(size);
    if (position > length)
        position = length;
}

void CDSQueueStream::Seek(longlong offset, int originMode) {
    if (!queue)
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    int distance = static_cast<int>(offset);
    int target;
    switch (originMode) {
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
        _Globals::ThrowStreamErrorNoReturn(SeekError, this, 0);
    position = target;
}

void CDSQueueStream::ReadBytes(void* buffer, uint size) {
    if (!queue)
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    if (position + static_cast<int>(size) > length)
        _Globals::ThrowStreamErrorNoReturn(ReadError, this, 0);
    int index = queue->readIndex + origin + position;
    if (index >= queue->capacity)
        index -= queue->capacity;
    uchar* cursor = static_cast<uchar*>(buffer);
    position += size;
    while (size) {
        uint contiguous = queue->capacity - index;
        uint chunk = size > contiguous ? contiguous : size;
        memcpy(cursor, queue->buffer.get() + index, chunk);
        cursor += chunk;
        index += chunk;
        size -= chunk;
        if (index == queue->capacity)
            index = 0;
    }
}

void CDSQueueStream::WriteBytes(const void* buffer, uint size) {
    if (!queue)
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    if (position + static_cast<int>(size) > length)
        _Globals::ThrowStreamErrorNoReturn(WriteError, this, 0);
    int index = queue->readIndex + origin + position;
    if (index >= queue->capacity)
        index -= queue->capacity;
    const uchar* cursor = static_cast<const uchar*>(buffer);
    position += size;
    while (size) {
        uint contiguous = queue->capacity - index;
        uint chunk = size > contiguous ? contiguous : size;
        memcpy(queue->buffer.get() + index, cursor, chunk);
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
