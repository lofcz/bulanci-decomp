#include "CDSStreams.h"
#include "GameText.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSException.h"
#include "IDSStreamable.h"
#include "_Globals.h"
#include "CDSSimpleException.h"
#include "CDSStreamException.h"
#include <string.h>
// !PROLOGUE END

// !FUNC 0x0047c9d0 BEGIN
CDSClassRegistry streamableInterface(IDSStreamable::InterfaceId);
// !FUNC 0x0047c9d0 END

// !FUNC 0x0047e750 BEGIN
// !FUNC 0x0047e750 END

// !FUNC 0x0047c9f0 BEGIN
CDSClassRegistry streamInterface(IDSStream::InterfaceId);
// !FUNC 0x0047c9f0 END

// !FUNC 0x0047e760 BEGIN
// !FUNC 0x0047e760 END

// !FUNC 0x00409110 BEGIN
void IDSStream::WriteString(CDsString text) {
    text.Write(this);
}
// !FUNC 0x00409110 END

// !FUNC 0x0042a9c0 BEGIN
void IDSStream::WriteLine(CDsString line, const wchar_t* separator) {
    line.WriteLine(this, separator);
}
// !FUNC 0x0042a9c0 END

// !FUNC 0x0042fd40 BEGIN
CDSObject* IDSStream::ReadObject() {
    uint classId;
    ReadBytes(&classId, sizeof(classId));
    if (!classId)
        return 0;
    CDSObject* object = static_cast<CDSObject*>(ClassRegEntry::InitializeByClassId(classId));
    try {
        IDSStreamable* streamable = static_cast<IDSStreamable*>(
            object->CheckedCast(IDSStreamable::InterfaceId));
        streamable->Deserialize(this);
    } catch (CDSException*) {
        object->ReleaseObject();
        throw;
    }
    return object;
}
// !FUNC 0x0042fd40 END

// !FUNC 0x0042fdf0 BEGIN
void IDSStream::CopyBulk64(IDSStream* source, longlong size, ProgressCallback progress,
                           void* context) {
    uchar buffer[64 * 1024];
    CopyProgress state;
    if (progress) {
        state.destination = this;
        state.total = size;
        state.copied = 0;
        if (!progress(&state, context))
            CDSSimpleException::CDSSimpleException_Throw(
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
                CDSSimpleException::CDSSimpleException_Throw(
                    CDSSimpleException::Cancelled, GameText::OperationCancelled);
        }
    }
}
// !FUNC 0x0042fdf0 END

// !FUNC 0x0042ff20 BEGIN
void IDSStream::WriteObject(CDSObject* object) {
    if (!object) {
        uint classId = 0;
        WriteBytes(&classId, sizeof(classId));
        return;
    }
    IDSStreamable* streamable = static_cast<IDSStreamable*>(
        object->CheckedCast(IDSStreamable::InterfaceId));
    int classId = object->GetObjectClassTable()->id;
    WriteBytes(&classId, sizeof(classId));
    streamable->Serialize(this);
}
// !FUNC 0x0042ff20 END

// !FUNC 0x004302e0 BEGIN
void _Globals::ThrowStreamErrorNoReturn(uint operation, IDSStream* stream, uint error) {
    throw new CDSStreamException(operation, stream, error);
}
// !FUNC 0x004302e0 END

// !FUNC 0x00430420 BEGIN
void CDSFilterStream::ReadBytes(void* buffer, uint size) {
    if (size) {
        if (endOffset >= 0 && sourcePosition + size > endOffset)
            _Globals::ThrowStreamErrorNoReturn(ReadError, this, ERROR_HANDLE_EOF);
        source->ReadBytes(buffer, size);
        sourcePosition += size;
    }
}
// !FUNC 0x00430420 END

// !FUNC 0x00430490 BEGIN
void CDSFilterStream::WriteBytes(const void* buffer, uint size) {
    if (size) {
        if (endOffset >= 0 && sourcePosition + size > endOffset)
            _Globals::ThrowStreamErrorNoReturn(WriteError, this, ERROR_HANDLE_EOF);
        source->WriteBytes(buffer, size);
        sourcePosition += size;
    }
}
// !FUNC 0x00430490 END

// !FUNC 0x00430500 BEGIN
void CDSFilterStream::Seek(longlong offset, int origin) {
    longlong target;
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
        _Globals::ThrowStreamErrorNoReturn(SeekError, this, ERROR_NEGATIVE_SEEK);
    if (endOffset >= 0 && target > endOffset)
        _Globals::ThrowStreamErrorNoReturn(SeekError, this, ERROR_HANDLE_EOF);
    source->Seek(target, SeekFromStart);
    sourcePosition = target;
}
// !FUNC 0x00430500 END

// !FUNC 0x004305c0 BEGIN
void CDSFilterStream::LockRegion(longlong offset, longlong size) {
    if (offset < startOffset || (endOffset >= 0 && offset + size > endOffset))
        _Globals::ThrowStreamErrorNoReturn(LockError, this, ERROR_LOCK_FAILED);
    source->LockRegion(offset, size);
}
// !FUNC 0x004305c0 END

// !FUNC 0x00430640 BEGIN
void CDSFilterStream::UnlockRegion(longlong offset, longlong size) {
    if (offset < startOffset || (endOffset >= 0 && offset + size > endOffset))
        _Globals::ThrowStreamErrorNoReturn(UnlockError, this, ERROR_NOT_LOCKED);
    source->UnlockRegion(offset, size);
}
// !FUNC 0x00430640 END

// !FUNC 0x004307f0 BEGIN
void CDSEasyMemStream::ReadBytes(void* data, uint count) {
    if (!count)
        return;
    if (!buffer.get())
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    int bytes = static_cast<int>(count);
    if (position + bytes > size)
        _Globals::ThrowStreamErrorNoReturn(ReadError, this, 0);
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
// !FUNC 0x004307f0 END

// !FUNC 0x004308c0 BEGIN
void CDSEasyMemStream::WriteBytes(const void* data, uint count) {
    if (!count)
        return;
    if (!buffer.get())
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    int bytes = static_cast<int>(count);
    CDSEasyMemStream_EnsureCapacity(position + bytes);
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
// !FUNC 0x004308c0 END

// !FUNC 0x00430980 BEGIN
void CDSEasyMemStream::Seek(longlong offset, int origin) {
    if (!buffer.get())
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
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
        _Globals::ThrowStreamErrorNoReturn(SeekError, this, 0);
    position = target;
}
// !FUNC 0x00430980 END

// !FUNC 0x004309f0 BEGIN
void CDSEasyMemStream::SetSize(longlong length) {
    if (!buffer.get())
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    if (length == UseCurrentPosition)
        length = position;
    int newSize = static_cast<int>(length);
    CDSEasyMemStream_EnsureCapacity(newSize);
    size = newSize;
    if (position > size)
        position = size;
}
// !FUNC 0x004309f0 END

// !FUNC 0x00430a70 BEGIN
uchar* CDSEasyMemStream::GetBuffer() {
    if (!buffer.get())
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    return buffer.get();
}
// !FUNC 0x00430a70 END

// !FUNC 0x00430c90 BEGIN
void IDSStream::RaiseUnsupportedOperation(uint error) {
    _Globals::ThrowStreamErrorNoReturn(error, this, ERROR_CALL_NOT_IMPLEMENTED);
}
// !FUNC 0x00430c90 END

// !FUNC 0x00430d00 BEGIN
void CDSFilterStream::SetSize(longlong size) {
    if (endOffset >= 0)
        RaiseUnsupportedOperation(SizeError);
    if (size == UseCurrentPosition)
        size = sourcePosition - startOffset;
    source->SetSize(startOffset + size);
}
// !FUNC 0x00430d00 END

// !FUNC 0x00430db0 BEGIN
void CDSEasyMemStream::LockRegion(longlong offset, longlong length) {
    RaiseUnsupportedOperation(LockError);
}
// !FUNC 0x00430db0 END

// !FUNC 0x00430dc0 BEGIN
void CDSEasyMemStream::UnlockRegion(longlong offset, longlong length) {
    RaiseUnsupportedOperation(UnlockError);
}
// !FUNC 0x00430dc0 END

// !FUNC 0x00430e70 BEGIN
CDSEasyMemStream* IDSStream::CreateFromSlice(longlong offset, int length) {
    Seek(offset, SeekFromStart);
    longlong available = GetSize() - offset;
    if (length == ToEnd || length > available)
        length = static_cast<int>(available);
    CDSStreamReference<CDSEasyMemStream> copy(
        new CDSEasyMemStream(length, CDSEasyMemStream::FixedCapacity));
    copy->SetSize(length);
    ReadBytes(copy->GetBuffer(), length);
    return copy.Detach();
}
// !FUNC 0x00430e70 END
