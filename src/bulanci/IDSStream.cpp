#include "IDSStream.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
#include "CDSEasyMemStream.h"
#include "CDSFilterStream.h"
#include "CDSSimpleException.h"
#include "CDSStreamException.h"
#include <string.h>
// !PROLOGUE END

// !FUNC 0x00409110 BEGIN
/* 409110-40916C 0005C */
void IDSStream::WriteString(CDsString text) {
    text.Write(this);
}
// !FUNC 0x00409110 END

// !FUNC 0x0042fdf0 BEGIN
/* 42FDF0-42FF19 00129 */
void IDSStream::CopyBulk64(IDSStream* source, longlong size, ProgressCallback progress, void* context) {
    uchar buffer[65536];
    CopyProgress state;
    if (progress) {
        state.destination = this;
        state.total = size;
        state.copied = 0;
        if (!progress(&state, context))
            CDSSimpleException::CDSSimpleException_Throw(4, 6);
    }
    while (size) {
        uint count = size > sizeof(buffer) ? sizeof(buffer) : static_cast<uint>(size);
        source->ReadBytes(buffer, count);
        WriteBytes(buffer, count);
        size -= count;
        if (progress) {
            state.copied += count;
            if (!progress(&state, context))
                CDSSimpleException::CDSSimpleException_Throw(4, 6);
        }
    }
}
// !FUNC 0x0042fdf0 END

// !FUNC 0x004302e0 BEGIN
/* 4302E0-430353 00073 */
void _Globals::ThrowStreamErrorNoReturn(uint error, IDSStream* stream, uint code) {
    throw new CDSStreamException(error, stream, code);
}
// !FUNC 0x004302e0 END

// !FUNC 0x00430420 BEGIN
/* 430420-430485 00065 */
void CDSFilterStream::ReadBytes(void* buffer, uint size) {
    if (size) {
        if (limit >= 0 && position + size > limit)
            _Globals::ThrowStreamErrorNoReturn(1, static_cast<IDSStream*>(this), 38);
        source->ReadBytes(buffer, size);
        position += size;
    }
}
// !FUNC 0x00430420 END

// !FUNC 0x00430490 BEGIN
/* 430490-4304F5 00065 */
void CDSFilterStream::WriteBytes(const void* buffer, uint size) {
    if (size) {
        if (limit >= 0 && position + size > limit)
            _Globals::ThrowStreamErrorNoReturn(2, static_cast<IDSStream*>(this), 38);
        source->WriteBytes(buffer, size);
        position += size;
    }
}
// !FUNC 0x00430490 END

// !FUNC 0x00430500 BEGIN
/* 430500-4305BE 000BE */
void CDSFilterStream::Seek(longlong offset, int mode) {
    longlong target;
    switch (mode) {
    case SeekFromStart:
        target = origin + offset;
        break;
    case SeekFromCurrent:
        target = position + offset;
        break;
    case SeekFromEnd:
        target = GetSize() - offset;
        break;
    }
    if (target < origin)
        _Globals::ThrowStreamErrorNoReturn(3, static_cast<IDSStream*>(this), 131);
    if (limit >= 0 && target > limit)
        _Globals::ThrowStreamErrorNoReturn(3, static_cast<IDSStream*>(this), 38);
    source->Seek(target, 0);
    position = target;
}
// !FUNC 0x00430500 END

// !FUNC 0x004305c0 BEGIN
/* 4305C0-430631 00071 */
void CDSFilterStream::LockRegion(longlong offset, longlong size) {
    if (offset < origin || (limit >= 0 && offset + size > limit))
        _Globals::ThrowStreamErrorNoReturn(5, static_cast<IDSStream*>(this), 167);
    source->LockRegion(offset, size);
}
// !FUNC 0x004305c0 END

// !FUNC 0x00430640 BEGIN
/* 430640-4306B1 00071 */
void CDSFilterStream::UnlockRegion(longlong offset, longlong size) {
    if (offset < origin || (limit >= 0 && offset + size > limit))
        _Globals::ThrowStreamErrorNoReturn(6, static_cast<IDSStream*>(this), 158);
    source->UnlockRegion(offset, size);
}
// !FUNC 0x00430640 END

// !FUNC 0x004307f0 BEGIN
/* 4307F0-4308BD 000CD */
void CDSEasyMemStream::ReadBytes(void* data, uint count) {
    if (!count)
        return;
    if (!buffer.get())
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(this), 0);
    int bytes = static_cast<int>(count);
    if (position + bytes > size)
        _Globals::ThrowStreamErrorNoReturn(1, static_cast<IDSStream*>(this), 0);
    if (!start) {
        memcpy(data, buffer.get() + position, bytes);
        position += bytes;
        return;
    }
    int index = start + position;
    if (index >= capacity) {
        memcpy(data, buffer.get() + (index - capacity), bytes);
        position += bytes;
        return;
    }
    uchar* out = static_cast<uchar*>(data);
    int wrapped = index - capacity + bytes;
    if (wrapped > 0)
        memcpy(out + (bytes - wrapped), buffer.get(), wrapped);
    memcpy(out, buffer.get() + index, capacity - index);
    position += bytes;
}
// !FUNC 0x004307f0 END

// !FUNC 0x004308c0 BEGIN
/* 4308C0-43097F 000BF */
void CDSEasyMemStream::WriteBytes(const void* data, uint count) {
    if (!count)
        return;
    if (!buffer.get())
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(this), 0);
    int bytes = static_cast<int>(count);
    CDSEasyMemStream_EnsureCapacity(position + bytes);
    const uchar* in = static_cast<const uchar*>(data);
    if (start) {
        int index = start + position;
        if (index < capacity) {
            int wrapped = index - capacity + bytes;
            if (wrapped > 0)
                memcpy(buffer.get(), in + (bytes - wrapped), wrapped);
            memcpy(buffer.get() + index, in, capacity - index);
        } else {
            memcpy(buffer.get() + (index - capacity), in, bytes);
        }
    } else {
        memcpy(buffer.get() + position, in, bytes);
    }
    position += bytes;
    if (position > size)
        size = position;
}
// !FUNC 0x004308c0 END

// !FUNC 0x00430980 BEGIN
/* 430980-4309EB 0006B */
void CDSEasyMemStream::Seek(longlong offset, int mode) {
    if (!buffer.get())
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(this), 0);
    int target;
    switch (mode) {
    case SeekFromStart:
        target = static_cast<int>(offset);
        break;
    case SeekFromCurrent:
        target = position + static_cast<int>(offset);
        break;
    case SeekFromEnd:
        target = size - static_cast<int>(offset);
        break;
    }
    if (target < 0 || target > size)
        _Globals::ThrowStreamErrorNoReturn(3, static_cast<IDSStream*>(this), 0);
    position = target;
}
// !FUNC 0x00430980 END

// !FUNC 0x004309f0 BEGIN
/* 4309F0-430A3F 0004F */
void CDSEasyMemStream::SetSize(longlong length) {
    if (!buffer.get())
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(this), 0);
    if (length == -1)
        length = position;
    CDSEasyMemStream_EnsureCapacity(static_cast<int>(length));
    size = static_cast<int>(length);
    if (position > size)
        position = size;
}
// !FUNC 0x004309f0 END

// !FUNC 0x00430a70 BEGIN
/* 430A70-430A84 00014 */
uchar* CDSEasyMemStream::GetBuffer() {
    if (!buffer.get())
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(this), 0);
    return buffer.get();
}
// !FUNC 0x00430a70 END

// !FUNC 0x00430c90 BEGIN
/* 430C90-430C9E 0000E */
void IDSStream::RaiseUnsupportedOperation(uint error) {
    _Globals::ThrowStreamErrorNoReturn(error, this, 120);
}
// !FUNC 0x00430c90 END

// These callers share the implementation above. Other stream units
// retain their return paths after calling RaiseUnsupportedOperation.
// !FUNC 0x00430d00 BEGIN
/* 430D00-430D53 00053 */
void CDSFilterStream::SetSize(longlong size) {
    if (limit >= 0)
        RaiseUnsupportedOperation(4);
    if (size == -1)
        size = position - origin;
    source->SetSize(origin + size);
}
// !FUNC 0x00430d00 END

// !FUNC 0x00430db0 BEGIN
/* 430DB0-430DB8 00008 */
void CDSEasyMemStream::LockRegion(longlong offset, longlong length) {
    RaiseUnsupportedOperation(5);
}
// !FUNC 0x00430db0 END

// !FUNC 0x00430dc0 BEGIN
/* 430DC0-430DC8 00008 */
void CDSEasyMemStream::UnlockRegion(longlong offset, longlong length) {
    RaiseUnsupportedOperation(6);
}
// !FUNC 0x00430dc0 END

// !FUNC 0x00430e70 BEGIN
/* 430E70-430F3B 000CB */
CDSEasyMemStream* IDSStream::CreateFromSlice(longlong offset, int length) {
    Seek(offset, 0);
    longlong available = GetSize() - offset;
    if (length == -1 || length > available)
        length = static_cast<int>(available);
    CDSStreamReference<CDSEasyMemStream> copy(new CDSEasyMemStream(length, 0));
    copy->SetSize(length);
    ReadBytes(copy->GetBuffer(), length);
    return copy.Detach();
}
// !FUNC 0x00430e70 END
