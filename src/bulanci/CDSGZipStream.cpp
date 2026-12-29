#include "CDSGZipStream.h"
#include "CDSAllocator.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
#include "CDSClassRegistry.h"
#include "CDSException.h"
#include <string.h>
#include <zlib.h>

CDSObject* CDSGZipStream::GetOwner() {
    return reinterpret_cast<CDSObject*>(this);
}

void CDSGZipStream::ReleaseObject() {
    ReleaseRef();
}
// !PROLOGUE END

// !FUNC 0x0047d360 BEGIN
/* 47D360-47D382 00022 */
ClassRegEntry gzipStreamClass(0x23, &DAT_004b7bfc, CDSGZipStream::CreateObject);
// !FUNC 0x0047d360 END

// !FUNC 0x0047eaa0 BEGIN
/* 47EAA0-47EAA1 00001 */
// Compiler-generated exit callback for gzipStreamClass.
// !FUNC 0x0047eaa0 END

// !FUNC 0x0047d390 BEGIN
/* 47D390-47D3B5 00025 */
CDSInterfaceLink gzipStreamReferenced(&gzipStreamClass, &DAT_004b7c20,
    CastClassInterface<CDSGZipStream, IDSReferenced>);
// !FUNC 0x0047d390 END

// !FUNC 0x0047eab0 BEGIN
/* 47EAB0-47EAB1 00001 */
// Compiler-generated exit callback for gzipStreamReferenced.
// !FUNC 0x0047eab0 END

// !FUNC 0x0047d3c0 BEGIN
/* 47D3C0-47D3E5 00025 */
CDSInterfaceLink gzipStreamStream(&gzipStreamClass, &DAT_004b7ce0,
    CastClassInterface<CDSGZipStream, IDSStream>);
// !FUNC 0x0047d3c0 END

// !FUNC 0x0047eac0 BEGIN
/* 47EAC0-47EAC1 00001 */
// Compiler-generated exit callback for gzipStreamStream.
// !FUNC 0x0047eac0 END

// !FUNC 0x0047d3f0 BEGIN
/* 47D3F0-47D415 00025 */
CDSInterfaceLink gzipStreamClonable(&gzipStreamClass, &DAT_004b7c28,
    CastClassInterface<CDSGZipStream, IDSClonable>);
// !FUNC 0x0047d3f0 END

// !FUNC 0x0047ead0 BEGIN
/* 47EAD0-47EAD1 00001 */
// Compiler-generated exit callback for gzipStreamClonable.
// !FUNC 0x0047ead0 END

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
ClassRegEntry* CDSGZipStream::GetObjectClassTable() { return &gzipStreamClass; }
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
CDsString CDSGZipStream::GetStreamName() { return stream->GetStreamName(); }
// !FUNC 0x004099b0 END

// !FUNC 0x004099d0 BEGIN
/* 4099D0-4099EE 0001E */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x004099d0 END

// !FUNC 0x00434e30 BEGIN
/* 434E30-434EDA 000AA */
int CDSGZipStream::Decompress(void* output, const void* input,
                              uint* outputSize, uint inputSize) {
    z_stream stream;
    stream.next_in = const_cast<Bytef*>(static_cast<const Bytef*>(input));
    stream.avail_in = inputSize;
    stream.next_out = static_cast<Bytef*>(output);
    stream.avail_out = *outputSize;
    stream.zalloc = 0;
    stream.zfree = 0;
    stream.opaque = 0;
    int result = inflateInit(&stream);
    if (result == Z_OK) {
        result = inflate(&stream, Z_FINISH);
        if (result != Z_STREAM_END) {
            inflateEnd(&stream);
            if (result == Z_OK)
                result = Z_BUF_ERROR;
        } else {
            *outputSize = stream.total_out;
            result = inflateEnd(&stream);
        }
    }
    return result;
}
// !FUNC 0x00434e30 END

// !FUNC 0x00434ee0 BEGIN
/* 434EE0-434F8C 000AC */
int CDSGZipStream::Compress(void* output, const void* input,
                            uint* outputSize, uint inputSize) {
    z_stream stream;
    stream.next_in = const_cast<Bytef*>(static_cast<const Bytef*>(input));
    stream.avail_in = inputSize;
    stream.next_out = static_cast<Bytef*>(output);
    stream.avail_out = *outputSize;
    stream.zalloc = 0;
    stream.zfree = 0;
    stream.opaque = 0;
    int result = deflateInit(&stream, Z_BEST_COMPRESSION);
    if (result == Z_OK) {
        result = deflate(&stream, Z_FINISH);
        if (result != Z_STREAM_END) {
            deflateEnd(&stream);
            if (result == Z_OK)
                result = Z_BUF_ERROR;
        } else {
            *outputSize = stream.total_out;
            result = deflateEnd(&stream);
        }
    }
    return result;
}
// !FUNC 0x00434ee0 END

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
    longlong remaining = data->size - blockOffset;
    length = static_cast<uint>(remaining < BlockSize ? remaining : BlockSize);
    const longlong* chunks = data->offsets;
    uint bytes = static_cast<uint>(chunks[index + 1] - chunks[index]);
    if (!bytes)
        return;
    stream->Seek(baseOffset + chunks[index], 0);
    if (bytes != length) {
        stream->ReadBytes(compressed.get(), bytes);

        // Q14: Capture both buffers before increasing the output capacity.
        const uchar* input = compressed.get();
        uchar* output = buffer.get();
        length += 64;
        if (Decompress(output, input, &length, bytes))
            _Globals::ThrowStreamErrorNoReturn(1, static_cast<IDSStream*>(this), 0);
    } else {
        stream->ReadBytes(buffer.get(), bytes);
    }
}
// !FUNC 0x00435050 END

// !FUNC 0x00435140 BEGIN
/* 435140-435218 000D8 */
void CDSGZipStream::WriteBuffer() {
    longlong* offsets = data->offsets;
    stream->Seek(baseOffset + offsets[blockIndex], 0);
    if (length) {
        uint compressedSize = CompressedCapacity;
        // Q14: Capture the input before the output for compression.
        uchar* input = buffer.get();
        uchar* output = compressed.get();
        if (Compress(output, input, &compressedSize, length))
            _Globals::ThrowStreamErrorNoReturn(2, static_cast<IDSStream*>(this), 0);
        uint ratio = compressedSize * 100 / length;
        if (ratio < 80)
            stream->WriteBytes(compressed.get(), compressedSize);
        else
            stream->WriteBytes(buffer.get(), length);
    }
    ++blockIndex;
    offsets[blockIndex] = stream->TellPosition() - baseOffset;
    ++data->blockCount;
    position = 0;
    length = 0;
    blockOffset += BlockSize;
}
// !FUNC 0x00435140 END

// !FUNC 0x00435220 BEGIN
/* 435220-4352D5 000B5 */
void CDSGZipStream::ReadBytes(void* destination, uint size) {
    if (!data)
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(this), 0);
    if (blockOffset + position + size > data->size)
        _Globals::ThrowStreamErrorNoReturn(1, static_cast<IDSStream*>(this), 0);
    uchar* out = static_cast<uchar*>(destination);
    while (size) {
        if (position == BlockSize)
            ReadBufferAt(blockOffset + BlockSize);
        uint count = size > length - position ? length - position : size;
        memcpy(out, buffer.get() + position, count);
        position += count;
        size -= count;
        out += count;
    }
}
// !FUNC 0x00435220 END

// !FUNC 0x004352e0 BEGIN
/* 4352E0-43535C 0007C */
void CDSGZipStream::WriteBytes(const void* source, uint count) {
    if (!data)
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(this), 0);
    const uchar* bytes = static_cast<const uchar*>(source);
    while (count) {
        if (length == BlockSize)
            WriteBuffer();
        uint chunk = count > BlockSize - position ? BlockSize - position : count;
        memcpy(buffer.get() + position, bytes, chunk);
        length += chunk;
        position += chunk;
        bytes += chunk;
        count -= chunk;
        data->size += chunk;
    }
}
// !FUNC 0x004352e0 END

// !FUNC 0x00435360 BEGIN
/* 435360-43538A 0002A */
longlong CDSGZipStream::GetSize() {
    if (!data)
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(this), 0);
    return data->size;
}
// !FUNC 0x00435360 END

// !FUNC 0x00435390 BEGIN
/* 435390-4353BC 0002C */
longlong CDSGZipStream::TellPosition() {
    if (!data)
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(this), 0);
    return blockOffset + position;
}
// !FUNC 0x00435390 END

// !FUNC 0x004353c0 BEGIN
/* 4353C0-435469 000A9 */
void CDSGZipStream::Seek(longlong offset, int origin) {
    if (flags != 1 || !data)
        _Globals::ThrowStreamErrorNoReturn(3, static_cast<IDSStream*>(this), 0);
    longlong target;
    switch (origin) {
    case 0: target = offset; break;
    case 1: target = blockOffset + position + offset; break;
    case 2: target = data->size - offset; break;
    }
    if (target < 0 || target > data->size)
        _Globals::ThrowStreamErrorNoReturn(3, static_cast<IDSStream*>(this), 0);
    ReadBufferAt(target);
}
// !FUNC 0x004353c0 END

// !FUNC 0x004354a0 BEGIN
/* 4354A0-43561D 0017D */
void CDSGZipStream::CloseInt() {
    if (!data)
        return;
    if (flags == 2) {
        WriteBuffer();
        longlong indexOffset = data->offsets[blockIndex];
        stream->Seek(baseOffset + 4, 0);
        stream->WriteBytes(&indexOffset, sizeof(indexOffset));
        stream->Seek(baseOffset + indexOffset, 0);

        // Q14: Take the size and offset table references separately.
        longlong& size = data->size;
        stream->WriteBytes(&size, sizeof(size));
        uint indexSize = (blockIndex + 1) * sizeof(longlong);
        uint compressedSize = indexSize * 2 + 12;
        CDSHeapBuffer index(compressedSize);
        const CDSGZipStreamData& table = *data;
        if (Compress(index.get(), table.offsets, &compressedSize, indexSize))
            _Globals::ThrowStreamErrorNoReturn(2, static_cast<IDSStream*>(this), 0);
        stream->WriteBytes(&compressedSize, sizeof(compressedSize));
        stream->WriteBytes(index.get(), compressedSize);
    }
    data.Clear();
    stream.Clear();
}
// !FUNC 0x004354a0 END

// !FUNC 0x00435620 BEGIN
/* 435620-435669 00049 */
void* CDSGZipStream::CreateObject() {
    return new CDSGZipStream;
}
// !FUNC 0x00435620 END

// !FUNC 0x00435670 BEGIN
/* 435670-4356DA 0006A */
void CDSGZipStream::AllocateBuffers() {
    buffer.allocate(BlockSize + 64);
    compressed.allocate(CompressedCapacity);
    position = 0;
    length = 0;
    blockOffset = 0;
    blockIndex = -1;
}
// !FUNC 0x00435670 END

// !FUNC 0x004356e0 BEGIN
/* 4356E0-43595E 0027E */
void CDSGZipStream::Open(IDSStream* source, bool writing) {
    baseOffset = source->TellPosition();
    stream.Reset(source);
    source->AddRef();
    flags = writing ? 2 : 1;
    CDSGZipStreamData* fresh = new CDSGZipStreamData;
    data.Reset(fresh);
    AllocateBuffers();
    const uint signature = 0x50495a47;
    // Q14: Declare both index sizes together before branching on the stream mode.
    uint compressedSize, indexSize;
    if (writing) {
        blockIndex = 0;
        uint magic = signature;
        source->WriteBytes(&magic, sizeof(magic));
        longlong indexOffset = 0;
        source->WriteBytes(&indexOffset, sizeof(indexOffset));
        CDSGZipStreamData& table = *data;
        table.offsets = static_cast<longlong*>(DAT_004b7c94.Allocate(22400 * sizeof(longlong)));
        data->offsets[0] = sizeof(magic) + sizeof(indexOffset);
        data->blockCount = 1;
        data->size = 0;
    } else {
        uint magic;
        source->ReadBytes(&magic, sizeof(magic));
        if (magic != signature)
            _Globals::ThrowStreamErrorNoReturn(0, static_cast<IDSStream*>(this), 0);
        longlong indexOffset;
        source->ReadBytes(&indexOffset, sizeof(indexOffset));
        source->Seek(baseOffset + indexOffset, 0);
        longlong& size = data->size;
        source->ReadBytes(&size, sizeof(size));
        data->blockCount = static_cast<uint>((data->size + BlockSize - 1) / BlockSize) + 2;
        stream->ReadBytes(&compressedSize, sizeof(compressedSize));
        CDSHeapBuffer index(compressedSize + 64);
        stream->ReadBytes(index.get(), compressedSize);
        indexSize = data->blockCount * sizeof(longlong);
        CDSGZipStreamData& table = *data;
        table.offsets = static_cast<longlong*>(DAT_004b7c94.Allocate(indexSize));
        if (Decompress(data->offsets, index.get(), &indexSize, compressedSize))
            _Globals::ThrowStreamErrorNoReturn(1, static_cast<IDSStream*>(this), 0);
        data->offsets[data->blockCount - 1] = data->offsets[data->blockCount - 2];
        ReadBufferAt(0);
    }
}
// !FUNC 0x004356e0 END

// !FUNC 0x00435960 BEGIN
/* 435960-435A20 000C0 */
CDSGZipStream::CDSGZipStream(IDSStream* source, bool writing) {
    try {
        Open(source, writing);
    } catch (CDSException*) {
        buffer.clear();
        compressed.clear();
        stream.Clear();
        data.Clear();
        throw;
    }
}
// !FUNC 0x00435960 END

// !FUNC 0x00435a20 BEGIN
/* 435A20-435AD7 000B7 */
void CDSGZipStream::InitClone(CDSGZipStream* other) {
    if (!other || other->flags != 1)
        _Globals::ThrowStreamErrorNoReturn(0, static_cast<IDSStream*>(this), 0);
    if (!other->data)
        _Globals::ThrowStreamErrorNoReturn(8, static_cast<IDSStream*>(other), 0);
    data = static_cast<CDSGZipStreamData*>(other->data);
    data->AddRef();
    CDSObject* copy = static_cast<IDSClonable*>(
        other->stream->GetOwner()->CheckedCast(2))->Clone();
    if (stream)
        stream->Release();
    if (copy)
        stream = static_cast<IDSStream*>(copy->CheckedCast(DAT_004b7ce0.id));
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
        buffer.clear();
        compressed.clear();
        stream.Clear();
        data.Clear();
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

