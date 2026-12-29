#include "CDSQueueStream.h"
#include "CDSClassRegistry.h"
#include "CDSException.h"
#include "CDSMemQueue.h"
#include "_Globals.h"
#include <string.h>

// !FUNC 0x0047daa0 BEGIN
ClassRegEntry queueStreamClass(CDSQueueStream::ClassId, &objectClass,
    CDSQueueStream::CreateObject);
// !FUNC 0x0047daa0 END

// !FUNC 0x0047ed60 BEGIN
// !FUNC 0x0047ed60 END

// !FUNC 0x0047dad0 BEGIN
CDSInterfaceLink queueStreamLink(&queueStreamClass, &streamInterface,
    CastClassInterface<CDSQueueStream, IDSStream>);
// !FUNC 0x0047dad0 END

// !FUNC 0x0047ed70 BEGIN
// !FUNC 0x0047ed70 END

// !FUNC 0x0047db00 BEGIN
CDSInterfaceLink queueReferencedLink(&queueStreamClass, &referencedInterface,
    CastClassInterface<CDSQueueStream, IDSReferenced>);
// !FUNC 0x0047db00 END

// !FUNC 0x0047ed80 BEGIN
// !FUNC 0x0047ed80 END

// !FUNC 0x0043c160 BEGIN
void* CDSQueueStream::CreateObject() {
    return new CDSQueueStream;
}
// !FUNC 0x0043c160 END

// !FUNC 0x004289a0 BEGIN
CDSQueueStream::CDSQueueStream(CDSMemQueue* source, int size, int offset) : queue(0) {
    AttachQueue(source, size, offset);
}
// !FUNC 0x004289a0 END

// !FUNC 0x0043bde0 BEGIN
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
// !FUNC 0x0043bde0 END

// !FUNC 0x0043be78 BEGIN
// !FUNC 0x0043be78 END

// !FUNC 0x00428960 BEGIN
// !FUNC 0x00428960 END

// !FUNC 0x00428a20 BEGIN
ClassRegEntry* CDSQueueStream::GetObjectClassTable() {
    return &queueStreamClass;
}
// !FUNC 0x00428a20 END

// !FUNC 0x00428a30 BEGIN
// !FUNC 0x00428a30 END

// !FUNC 0x00428a40 BEGIN
// !FUNC 0x00428a40 END

// !FUNC 0x00428a50 BEGIN
CDSQueueStream::~CDSQueueStream() {
    DetachQueue();
}
// !FUNC 0x00428a50 END

// !FUNC 0x0043be90 BEGIN
void CDSQueueStream::DetachQueue() {
    if (queue) {
        queue->Unlock();
        queue = 0;
    }
}
// !FUNC 0x0043be90 END

// !FUNC 0x00428ab0 BEGIN
// !FUNC 0x00428ab0 END

// !FUNC 0x00428d30 BEGIN
// !FUNC 0x00428d30 END

// !FUNC 0x00433c60 BEGIN
void CDSQueueStream::ReleaseObject() {
    ReleaseRef();
}
// !FUNC 0x00433c60 END

// !FUNC 0x00433d60 BEGIN
// !FUNC 0x00433d60 END

// !FUNC 0x0043beb0 BEGIN
longlong CDSQueueStream::GetSize() {
    if (!queue)
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    return length;
}
// !FUNC 0x0043beb0 END

// !FUNC 0x0043bee0 BEGIN
longlong CDSQueueStream::TellPosition() {
    if (!queue)
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    return position;
}
// !FUNC 0x0043bee0 END

// !FUNC 0x0043bf10 BEGIN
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
// !FUNC 0x0043bf10 END

// !FUNC 0x0043bf80 BEGIN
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
// !FUNC 0x0043bf80 END

// !FUNC 0x0043c000 BEGIN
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
// !FUNC 0x0043c000 END

// !FUNC 0x0043c0b0 BEGIN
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
// !FUNC 0x0043c0b0 END

// !FUNC 0x0043c1a0 BEGIN
CDsString CDSQueueStream::GetStreamName() {
    return CDsString(L"QueueStream");
}
// !FUNC 0x0043c1a0 END
