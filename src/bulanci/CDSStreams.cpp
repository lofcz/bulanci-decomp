#include "CDSStreams.h"
#include "GameText.h"
#include "CDSClassRegistry.h"
#include "CDSException.h"
#include "IDSStreamable.h"
#include "CDSSimpleException.h"
#include "CDSStreamException.h"
#include <string.h>

CDSClassRegistry IDSStreamable::interfaceInfo(InterfaceId);

CDSClassRegistry IDSStream::interfaceInfo(InterfaceId);

ClassRegEntry CDSStreamException::classInfo(ClassId, &CDSException::classInfo,
    CreateObject);

ClassRegEntry CDSFilterStream::classInfo(ClassId, &CDSObject::classInfo,
    CreateObject);

CDSInterfaceLink CDSFilterStream::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSFilterStream, IDSReferenced>);

CDSInterfaceLink CDSFilterStream::streamLink(&classInfo, &IDSStream::interfaceInfo,
    CastClassInterface<CDSFilterStream, IDSStream>);

CDSInterfaceLink CDSFilterStream::clonableLink(&classInfo, &IDSClonable::interfaceInfo,
    CastClassInterface<CDSFilterStream, IDSClonable>);

ClassRegEntry CDSEasyMemStream::classInfo(ClassId, &CDSObject::classInfo,
    CreateObject);

CDSInterfaceLink CDSEasyMemStream::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSEasyMemStream, IDSReferenced>);

CDSInterfaceLink CDSEasyMemStream::streamLink(&classInfo, &IDSStream::interfaceInfo,
    CastClassInterface<CDSEasyMemStream, IDSStream>);

CDSClassRegistry* IDSStreamable::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

CDSClassRegistry* IDSStream::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

void IDSStream::WriteString(CDsString text) {
    text.Write(this);
}

void IDSStream::WriteLine(CDsString line, const wchar_t* separator) {
    line.WriteLine(this, separator);
}

CDSObject* IDSStream::ReadObject() {
    uint classId;
    ReadBytes(&classId, sizeof(classId));
    if (!classId)
        return 0;
    CDSObject* object = static_cast<CDSObject*>(ClassRegEntry::InitializeByClassId(classId));
    try {
        IDSStreamable* streamable = object->CheckedCast<IDSStreamable>();
        streamable->Deserialize(this);
    } catch (CDSException*) {
        object->ReleaseObject();
        throw;
    }
    return object;
}

void IDSStream::WriteObject(CDSObject* object) {
    if (!object) {
        uint classId = 0;
        WriteBytes(&classId, sizeof(classId));
        return;
    }
    IDSStreamable* streamable = object->CheckedCast<IDSStreamable>();
    uint classId = object->GetObjectClassTable()->id;
    WriteBytes(&classId, sizeof(classId));
    streamable->Serialize(this);
}

void IDSStream::CopyBulk64(IDSStream* source, LONGLONG size, ProgressCallback progress,
                           void* context) {
    uchar buffer[64 * 1024];
    CopyProgress state;
    if (progress) {
        state.destination = this;
        state.total = size;
        state.copied = 0;
        if (!progress(&state, context))
            CDSSimpleException::Throw(
                CDSSimpleException::Cancelled, GameText::OperationCancelled);
    }
    while (size) {
        uint count = size > sizeof(buffer) ? sizeof(buffer) : static_cast<uint>(size);
        source->ReadBytes(buffer, count);
        WriteBytes(buffer, count);
        size -= count;
        if (progress) {
            state.copied += count;
            if (!progress(&state, context))
                CDSSimpleException::Throw(
                    CDSSimpleException::Cancelled, GameText::OperationCancelled);
        }
    }
}

CDSEasyMemStream* IDSStream::CreateFromSlice(LONGLONG offset, int length) {
    Seek(offset, SeekFromStart);
    LONGLONG available = GetSize() - offset;
    if (length == ToEnd || length > available)
        length = static_cast<int>(available);
    CDSReference<CDSEasyMemStream> copy(
        new CDSEasyMemStream(length, CDSEasyMemStream::FixedCapacity));
    copy->SetSize(length);
    ReadBytes(copy->GetBuffer(), length);
    return copy.Detach();
}

void IDSStream::RaiseUnsupportedOperation(OperationError error) {
    CDSStreamException::Throw(error, this, ERROR_CALL_NOT_IMPLEMENTED);
}

CDSStreamException::CDSStreamException(IDSStream::OperationError operation, IDSStream* stream)
    : CDSException(FileError, GameText::FileError, true), operation(operation), lastError(GetLastError()) {
    streamName = stream->GetStreamName();
}

CDSStreamException::CDSStreamException(IDSStream::OperationError operation, IDSStream* stream, DWORD error)
    : CDSException(FileError, GameText::FileError, true), operation(operation), lastError(error) {
    streamName = stream->GetStreamName();
}

ClassRegEntry* CDSStreamException::GetObjectClassTable() {
    return &classInfo;
}

void* CDSStreamException::CreateObject() {
    return new CDSStreamException;
}

const wchar_t* CDSStreamException::FormatMessage(const wchar_t* format) {
    if (lastError != ERROR_SUCCESS)
        systemMessage = CDsString::FromWin32Error(lastError);
    formattedMessage.Format(format, operation, streamName.Data(), systemMessage.Data());
    return formattedMessage.c_str();
}

void CDSStreamException::ThrowLastError(IDSStream::OperationError operation, IDSStream* stream) {
    throw new CDSStreamException(operation, stream);
}

void CDSStreamException::Throw(IDSStream::OperationError operation, IDSStream* stream, DWORD systemError) {
    throw new CDSStreamException(operation, stream, systemError);
}

CDSFilterStream::CDSFilterStream(IDSStream* stream, LONGLONG start, LONGLONG end) {
    BindSource(stream, start, end);
}

CDSFilterStream::~CDSFilterStream() {
    ReleaseInnerStream();
}

ClassRegEntry* CDSFilterStream::GetObjectClassTable() {
    return &classInfo;
}

void* CDSFilterStream::CreateObject() {
    return new CDSFilterStream;
}

CDSObject* CDSFilterStream::Clone() {
    IDSClonable* clonable = source->GetOwnerAs<IDSClonable>();
    CDSObject* clone = clonable->Clone();
    CDSStreamRef copy(clone, IDSStream::interfaceInfo);
    CDSFilterStream* filter = new CDSFilterStream(copy, startOffset, endOffset);
    copy.Detach();
    return filter;
}

void CDSFilterStream::BindSource(IDSStream* stream, LONGLONG start, LONGLONG end) {
    stream->AddRef();
    source.Reset(stream);
    startOffset = start;
    sourcePosition = start;
    endOffset = end;
    flags = source->flags;
    source->Seek(startOffset, SeekFromStart);
}

void CDSFilterStream::ReleaseInnerStream() {
    source.Clear();
}

void CDSFilterStream::Close() {
    ReleaseInnerStream();
    flags = Closed;
}

CDsString CDSFilterStream::GetStreamName() {
    return source->GetStreamName();
}

LONGLONG CDSFilterStream::GetSize() {
    LONGLONG size = source->GetSize();
    if (endOffset >= 0 && size > endOffset)
        size = endOffset;
    return size - startOffset;
}

LONGLONG CDSFilterStream::TellPosition() {
    return sourcePosition - startOffset;
}

void CDSFilterStream::ReadBytes(void* buffer, uint size) {
    if (size) {
        if (endOffset >= 0 && sourcePosition + size > endOffset)
            CDSStreamException::Throw(ReadError, this, ERROR_HANDLE_EOF);
        source->ReadBytes(buffer, size);
        sourcePosition += size;
    }
}

void CDSFilterStream::WriteBytes(const void* buffer, uint size) {
    if (size) {
        if (endOffset >= 0 && sourcePosition + size > endOffset)
            CDSStreamException::Throw(WriteError, this, ERROR_HANDLE_EOF);
        source->WriteBytes(buffer, size);
        sourcePosition += size;
    }
}

void CDSFilterStream::Flush() {
    source->Flush();
}

void CDSFilterStream::Seek(LONGLONG offset, int origin) {
    LONGLONG target;
    switch (origin) {
    case SeekFromStart:
        target = startOffset + offset;
        break;
    case SeekFromCurrent:
        target = sourcePosition + offset;
        break;
    case SeekFromEnd:
        target = GetSize() - offset;
        break;
    }
    if (target < startOffset)
        CDSStreamException::Throw(SeekError, this, ERROR_NEGATIVE_SEEK);
    if (endOffset >= 0 && target > endOffset)
        CDSStreamException::Throw(SeekError, this, ERROR_HANDLE_EOF);
    source->Seek(target, SeekFromStart);
    sourcePosition = target;
}

void CDSFilterStream::SetSize(LONGLONG size) {
    if (endOffset >= 0)
        RaiseUnsupportedOperation(SizeError);
    if (size == UseCurrentPosition)
        size = sourcePosition - startOffset;
    source->SetSize(startOffset + size);
}

void CDSFilterStream::LockRegion(LONGLONG offset, LONGLONG size) {
    if (offset < startOffset || (endOffset >= 0 && offset + size > endOffset))
        CDSStreamException::Throw(LockError, this, ERROR_LOCK_FAILED);
    source->LockRegion(offset, size);
}

void CDSFilterStream::UnlockRegion(LONGLONG offset, LONGLONG size) {
    if (offset < startOffset || (endOffset >= 0 && offset + size > endOffset))
        CDSStreamException::Throw(UnlockError, this, ERROR_NOT_LOCKED);
    source->UnlockRegion(offset, size);
}

CDSEasyMemStream::CDSEasyMemStream(int initialCapacity, int growthStep) {
    InitBackingBuffer(initialCapacity, growthStep);
}

CDSEasyMemStream::~CDSEasyMemStream() {
    ReleaseBackingBuffer();
}

ClassRegEntry* CDSEasyMemStream::GetObjectClassTable() {
    return &classInfo;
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

void CDSEasyMemStream::ReleaseBackingBuffer() {
    buffer.clear();
}

void CDSEasyMemStream::Close() {
    ReleaseBackingBuffer();
    flags = Closed;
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

uchar* CDSEasyMemStream::GetBuffer() {
    if (!buffer.get())
        CDSStreamException::Throw(ClosedError, this);
    return buffer.get();
}

CDsString CDSEasyMemStream::GetStreamName() {
    return CDsString(L"EasyMemoryStream");
}

LONGLONG CDSEasyMemStream::GetSize() {
    return size;
}

LONGLONG CDSEasyMemStream::TellPosition() {
    return position;
}

void CDSEasyMemStream::ReadBytes(void* data, uint count) {
    if (!count)
        return;
    if (!buffer.get())
        CDSStreamException::Throw(ClosedError, this);
    int bytes = static_cast<int>(count);
    if (position + bytes > size)
        CDSStreamException::Throw(ReadError, this);
    if (!bufferStart) {
        memcpy(data, &buffer[position], bytes);
        position += bytes;
        return;
    }
    int index = bufferStart + position;
    if (index >= capacity) {
        memcpy(data, &buffer[index - capacity], bytes);
        position += bytes;
        return;
    }
    uchar* destination = static_cast<uchar*>(data);
    int wrappedBytes = index + bytes - capacity;
    if (wrappedBytes > 0)
        memcpy(destination + (bytes - wrappedBytes), buffer.get(), wrappedBytes);
    memcpy(destination, &buffer[index], capacity - index);
    position += bytes;
}

void CDSEasyMemStream::WriteBytes(const void* data, uint count) {
    if (!count)
        return;
    if (!buffer.get())
        CDSStreamException::Throw(ClosedError, this);
    int bytes = static_cast<int>(count);
    EnsureCapacity(position + bytes);
    const uchar* source = static_cast<const uchar*>(data);
    if (bufferStart) {
        int index = bufferStart + position;
        if (index < capacity) {
            int wrappedBytes = index + bytes - capacity;
            if (wrappedBytes > 0)
                memcpy(buffer.get(), source + (bytes - wrappedBytes), wrappedBytes);
            memcpy(&buffer[index], source, capacity - index);
        } else {
            memcpy(&buffer[index - capacity], source, bytes);
        }
    } else {
        memcpy(&buffer[position], source, bytes);
    }
    position += bytes;
    if (position > size)
        size = position;
}

void CDSEasyMemStream::Seek(LONGLONG offset, int origin) {
    if (!buffer.get())
        CDSStreamException::Throw(ClosedError, this);
    int distance = static_cast<int>(offset);
    int target;
    switch (origin) {
    case SeekFromStart:
        target = distance;
        break;
    case SeekFromCurrent:
        target = position + distance;
        break;
    case SeekFromEnd:
        target = size - distance;
        break;
    }
    if (target < 0 || target > size)
        CDSStreamException::Throw(SeekError, this);
    position = target;
}

void CDSEasyMemStream::SetSize(LONGLONG length) {
    if (!buffer.get())
        CDSStreamException::Throw(ClosedError, this);
    if (length == UseCurrentPosition)
        length = position;
    int newSize = static_cast<int>(length);
    EnsureCapacity(newSize);
    size = newSize;
    if (position > size)
        position = size;
}

void CDSEasyMemStream::LockRegion(LONGLONG offset, LONGLONG length) {
    RaiseUnsupportedOperation(LockError);
}

void CDSEasyMemStream::UnlockRegion(LONGLONG offset, LONGLONG length) {
    RaiseUnsupportedOperation(UnlockError);
}
