#include "CDSGZipStream.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
#include "CDSClassRegistry.h"
#include "CDSException.h"
#include <string.h>

inline CDSGZipStream::Buffer::~Buffer() {
    if (ptr)
        reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_Free(ptr);
}

template<class T>
void CDSGZipStream::Ref<T>::Reset() {
    if (ptr)
        Release(ptr);
    ptr = 0;
}

void CDSGZipStream::Buffer::Reset() {
    if (ptr)
        reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_Free(ptr);
    ptr = 0;
}

inline void AllocateBuffer(uchar*& buffer, uint size) {
    _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
    if (buffer)
        allocator->Runtime_Free(buffer);
    buffer = 0;
    buffer = static_cast<uchar*>(allocator->Runtime_MallocOrThrow(size));
}

class CompressedIndex {
public:
    void* bytes;
    explicit CompressedIndex(uint capacity)
        : bytes(reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_MallocOrThrow(capacity)) {}
    ~CompressedIndex() {
        if (bytes)
            reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_Free(bytes);
    }
};

inline void ReleaseStream(IDSStream*& stream) {
    if (stream)
        stream->Release();
    stream = 0;
}

CDSObject* CDSGZipStream::GetOwner() {
    return reinterpret_cast<CDSObject*>(this);
}

void CDSGZipStream::ReleaseObject() {
    ReleaseRef();
}
// !PROLOGUE END

// !FUNC 0x00409030 BEGIN
/* 409030-409044 00014 */
void CDSGZipStream::Close() {
    CloseInt();
    flags = Closed;
}
// !FUNC 0x00409030 END

// !FUNC 0x004098a0 BEGIN
/* 4098A0-40995B 000BB */
CDSGZipStream::~CDSGZipStream() { CloseInt(); }
// !FUNC 0x004098a0 END

// !FUNC 0x00409960 BEGIN
/* 409960-409966 00006 */
char** CDSGZipStream::GetObjectClassTable() { return reinterpret_cast<char**>(&DAT_004b8210); }
// !FUNC 0x00409960 END

// !FUNC 0x00409980 BEGIN
/* 409980-409988 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00409980 END

// !FUNC 0x00409990 BEGIN
/* 409990-409998 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00409990 END

// !FUNC 0x004099a0 BEGIN
/* 4099A0-4099A8 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x004099a0 END

// !FUNC 0x004099b0 BEGIN
/* 4099B0-4099D0 00020 */
CDsString CDSGZipStream::GetStreamName() { return stream.ptr->GetStreamName(); }
// !FUNC 0x004099b0 END

// !FUNC 0x004099d0 BEGIN
/* 4099D0-4099EE 0001E */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x004099d0 END

// !FUNC 0x00434f90 BEGIN
/* 434F90-434F9A 0000A */
void CDSGZipStream::UnlockRegion(longlong, longlong) {
    RaiseUnsupportedOperation(6);
}
// !FUNC 0x00434f90 END

// !FUNC 0x00435050 BEGIN
/* 435050-435140 000F0 */
void CDSGZipStream::ReadBufferAt(longlong target) {
    uint index = static_cast<uint>(target / BlockSize);
    blockOffset = static_cast<longlong>(index) * BlockSize;
    position = static_cast<uint>(target - blockOffset);
    if (blockIndex == index)
        return;
    blockIndex = index;
    longlong remaining = data.ptr->size - blockOffset;
    length = static_cast<uint>(remaining < BlockSize ? remaining : BlockSize);
    const longlong* chunks = data.ptr->offsets;
    uint bytes = static_cast<uint>(chunks[index + 1] - chunks[index]);
    if (!bytes)
        return;
    stream.ptr->Seek(baseOffset + chunks[index], 0);
    if (bytes != length) {
        stream.ptr->ReadBytes(compressed.ptr, bytes);

        // Q14: Capture both buffers before increasing the output capacity.
        const uchar* input = compressed.ptr;
        uchar* output = buffer.ptr;
        length += 64;
        if (_Globals::CDSGZipStream_Decompress_static(reinterpret_cast<uint>(output),
                reinterpret_cast<int>(input), &length, bytes))
            _Globals::ThrowStreamErrorNoReturn(1, static_cast<IDSStream*>(this), 0);
    } else {
        stream.ptr->ReadBytes(buffer.ptr, bytes);
    }
}
// !FUNC 0x00435050 END

// !FUNC 0x00435140 BEGIN
/* 435140-435218 000D8 */
void CDSGZipStream::WriteBuffer() {
    longlong* offsets = data.ptr->offsets;
    stream.ptr->Seek(baseOffset + offsets[blockIndex], 0);
    if (length) {
        uint compressedSize = CompressedCapacity;
        // Q14: Capture the input before the output for compression.
        uchar* input = buffer.ptr;
        uchar* output = compressed.ptr;
        if (_Globals::CDSGZipStream_Compress_static(reinterpret_cast<uint>(output),
                reinterpret_cast<int>(input), &compressedSize, length))
            _Globals::ThrowStreamErrorNoReturn(2, static_cast<IDSStream*>(this), 0);
        uint ratio = compressedSize * 100 / length;
        if (ratio < 80)
            stream.ptr->WriteBytes(compressed.ptr, compressedSize);
        else
            stream.ptr->WriteBytes(buffer.ptr, length);
    }
    ++blockIndex;
    offsets[blockIndex] = stream.ptr->TellPosition() - baseOffset;
    ++data.ptr->blockCount;
    position = 0;
    length = 0;
    blockOffset += BlockSize;
}
// !FUNC 0x00435140 END

// !FUNC 0x00435220 BEGIN
/* 435220-4352D5 000B5 */
void CDSGZipStream::ReadBytes(void* destination, uint size) {
    if (!data.ptr)
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(this), 0);
    if (blockOffset + position + size > data.ptr->size)
        _Globals::ThrowStreamErrorNoReturn(1, static_cast<IDSStream*>(this), 0);
    uchar* out = static_cast<uchar*>(destination);
    while (size) {
        if (position == BlockSize)
            ReadBufferAt(blockOffset + BlockSize);
        uint count = size > length - position ? length - position : size;
        memcpy(out, buffer.ptr + position, count);
        position += count;
        size -= count;
        out += count;
    }
}
// !FUNC 0x00435220 END

// !FUNC 0x004352e0 BEGIN
/* 4352E0-43535C 0007C */
void CDSGZipStream::WriteBytes(const void* source, uint count) {
    if (!data.ptr)
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(this), 0);
    const uchar* bytes = static_cast<const uchar*>(source);
    while (count) {
        if (length == BlockSize)
            WriteBuffer();
        uint chunk = count > BlockSize - position ? BlockSize - position : count;
        memcpy(buffer.ptr + position, bytes, chunk);
        length += chunk;
        position += chunk;
        bytes += chunk;
        count -= chunk;
        data.ptr->size += chunk;
    }
}
// !FUNC 0x004352e0 END

// !FUNC 0x00435360 BEGIN
/* 435360-43538A 0002A */
longlong CDSGZipStream::GetSize() {
    if (!data.ptr)
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(this), 0);
    return data.ptr->size;
}
// !FUNC 0x00435360 END

// !FUNC 0x00435390 BEGIN
/* 435390-4353BC 0002C */
longlong CDSGZipStream::TellPosition() {
    if (!data.ptr)
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(this), 0);
    return blockOffset + position;
}
// !FUNC 0x00435390 END

// !FUNC 0x004353c0 BEGIN
/* 4353C0-435469 000A9 */
void CDSGZipStream::Seek(longlong offset, int origin) {
    if (flags != 1 || !data.ptr)
        _Globals::ThrowStreamErrorNoReturn(3, static_cast<IDSStream*>(this), 0);
    longlong target;
    switch (origin) {
    case 0: target = offset; break;
    case 1: target = blockOffset + position + offset; break;
    case 2: target = data.ptr->size - offset; break;
    }
    if (target < 0 || target > data.ptr->size)
        _Globals::ThrowStreamErrorNoReturn(3, static_cast<IDSStream*>(this), 0);
    ReadBufferAt(target);
}
// !FUNC 0x004353c0 END

// !FUNC 0x004354a0 BEGIN
/* 4354A0-43561D 0017D */
void CDSGZipStream::CloseInt() {
    if (!data.ptr)
        return;
    if (flags == 2) {
        WriteBuffer();
        longlong indexOffset = data.ptr->offsets[blockIndex];
        stream.ptr->Seek(baseOffset + 4, 0);
        stream.ptr->WriteBytes(&indexOffset, sizeof(indexOffset));
        stream.ptr->Seek(baseOffset + indexOffset, 0);

        // Q14: Take the size and offset table references separately.
        longlong& size = data.ptr->size;
        stream.ptr->WriteBytes(&size, sizeof(size));
        uint indexSize = (blockIndex + 1) * sizeof(longlong);
        uint compressedSize = indexSize * 2 + 12;
        CompressedIndex index(compressedSize);
        const CDSGZipStreamData& table = *data.ptr;
        if (_Globals::CDSGZipStream_Compress_static(reinterpret_cast<uint>(index.bytes),
                reinterpret_cast<int>(table.offsets), &compressedSize, indexSize))
            _Globals::ThrowStreamErrorNoReturn(2, static_cast<IDSStream*>(this), 0);
        stream.ptr->WriteBytes(&compressedSize, sizeof(compressedSize));
        stream.ptr->WriteBytes(index.bytes, compressedSize);
    }
    if (data.ptr)
        data.ptr->ReleaseObject();
    data.ptr = 0;
    ReleaseStream(stream.ptr);
}
// !FUNC 0x004354a0 END

// !FUNC 0x00435670 BEGIN
/* 435670-4356DA 0006A */
void CDSGZipStream::AllocateBuffers() {
    AllocateBuffer(buffer.ptr, BlockSize + 64);
    AllocateBuffer(compressed.ptr, CompressedCapacity);
    position = 0;
    length = 0;
    blockOffset = 0;
    blockIndex = -1;
}
// !FUNC 0x00435670 END

// !FUNC 0x00435a20 BEGIN
/* 435A20-435AD7 000B7 */
void CDSGZipStream::InitClone(CDSGZipStream* other) {
    if (!other || other->flags != 1)
        _Globals::ThrowStreamErrorNoReturn(0, static_cast<IDSStream*>(this), 0);
    if (!other->data.ptr)
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(other), 0);
    data.ptr = other->data.ptr;
    ++data.ptr->refCount;
    CDSObject* copy = static_cast<IDSClonable*>(
        static_cast<CDSRegisteredObject*>(other->stream.ptr->GetOwner())->CheckedCast(2))->Clone();
    if (stream.ptr)
        stream.ptr->Release();
    if (copy)
        stream.ptr = static_cast<IDSStream*>(static_cast<CDSRegisteredObject*>(copy)->CheckedCast(
            *reinterpret_cast<uint*>(&DAT_004b7ce4)));
    baseOffset = other->baseOffset;
    flags = 1;
    AllocateBuffers();
    ReadBufferAt(0);
}
// !FUNC 0x00435a20 END

// !FUNC 0x00435ae0 BEGIN
/* 435AE0-435B9A 000BA */
CDSGZipStream::CDSGZipStream(CDSGZipStream* other) {
    try {
        InitClone(other);
    } catch (CDSException*) {
        buffer.Reset();
        compressed.Reset();
        stream.Reset();
        data.Reset();
        throw;
    }
}
// !FUNC 0x00435ae0 END

// !FUNC 0x00435ba0 BEGIN
/* 435BA0-435C0D 0006D */
CDSObject* CDSGZipStream::Clone() { return reinterpret_cast<CDSObject*>(new CDSGZipStream(this)); }
// !FUNC 0x00435ba0 END

// !FUNC 0x0043bff0 BEGIN
/* 43BFF0-43BFFA 0000A */
void CDSGZipStream::LockRegion(longlong, longlong) {
    RaiseUnsupportedOperation(5);
}
// !FUNC 0x0043bff0 END

void CDSGZipStream::Flush() {
    RaiseUnsupportedOperation(7);
}

void CDSGZipStream::SetSize(longlong) {
    RaiseUnsupportedOperation(4);
}

