#include "CDSGZipStream.h"
#include "CDSAllocator.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
#include "CDSClassRegistry.h"
#include "CDSException.h"
#include <string.h>
#include <zlib.h>

CDSObject* CDSGZipStream::GetOwner() {
    return this;
}

void CDSGZipStream::ReleaseObject() {
    ReleaseRef();
}
// !PROLOGUE END

// !FUNC 0x0047d360 BEGIN
ClassRegEntry gzipStreamClass(CDSGZipStream::ClassId, &objectClass, CDSGZipStream::CreateObject);
// !FUNC 0x0047d360 END

// !FUNC 0x0047eaa0 BEGIN
// !FUNC 0x0047eaa0 END

// !FUNC 0x0047d390 BEGIN
CDSInterfaceLink gzipStreamReferenced(&gzipStreamClass, &referencedInterface,
    CastClassInterface<CDSGZipStream, IDSReferenced>);
// !FUNC 0x0047d390 END

// !FUNC 0x0047eab0 BEGIN
// !FUNC 0x0047eab0 END

// !FUNC 0x0047d3c0 BEGIN
CDSInterfaceLink gzipStreamStream(&gzipStreamClass, &streamInterface,
    CastClassInterface<CDSGZipStream, IDSStream>);
// !FUNC 0x0047d3c0 END

// !FUNC 0x0047eac0 BEGIN
// !FUNC 0x0047eac0 END

// !FUNC 0x0047d3f0 BEGIN
CDSInterfaceLink gzipStreamClonable(&gzipStreamClass, &clonableInterface,
    CastClassInterface<CDSGZipStream, IDSClonable>);
// !FUNC 0x0047d3f0 END

// !FUNC 0x0047ead0 BEGIN
// !FUNC 0x0047ead0 END

// !FUNC 0x00409030 BEGIN
void CDSGZipStream::Close() {
    CloseInt();
    flags = Closed;
}
// !FUNC 0x00409030 END

// !FUNC 0x004098a0 BEGIN
CDSGZipStream::~CDSGZipStream() {
    CloseInt();
}
// !FUNC 0x004098a0 END

// !FUNC 0x00409960 BEGIN
ClassRegEntry* CDSGZipStream::GetObjectClassTable() {
    return &gzipStreamClass;
}
// !FUNC 0x00409960 END

// !FUNC 0x00409980 BEGIN
// !FUNC 0x00409980 END

// !FUNC 0x00409990 BEGIN
// !FUNC 0x00409990 END

// !FUNC 0x004099a0 BEGIN
// !FUNC 0x004099a0 END

// !FUNC 0x004099b0 BEGIN
CDsString CDSGZipStream::GetStreamName() {
    return backingStream->GetStreamName();
}
// !FUNC 0x004099b0 END

// !FUNC 0x004099d0 BEGIN
// !FUNC 0x004099d0 END

// !FUNC 0x00434e30 BEGIN
int CDSGZipStream::Decompress(void* output, const void* input,
                              uint* outputSize, uint inputSize) {
    z_stream stream;
    stream.next_in = const_cast<Bytef*>(static_cast<const Bytef*>(input));
    stream.avail_in = inputSize;
    stream.next_out = static_cast<Bytef*>(output);
    stream.avail_out = *outputSize;
    stream.zalloc = Z_NULL;
    stream.zfree = Z_NULL;
    stream.opaque = Z_NULL;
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
int CDSGZipStream::Compress(void* output, const void* input,
                            uint* outputSize, uint inputSize) {
    z_stream stream;
    stream.next_in = const_cast<Bytef*>(static_cast<const Bytef*>(input));
    stream.avail_in = inputSize;
    stream.next_out = static_cast<Bytef*>(output);
    stream.avail_out = *outputSize;
    stream.zalloc = Z_NULL;
    stream.zfree = Z_NULL;
    stream.opaque = Z_NULL;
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
void CDSGZipStream::UnlockRegion(longlong, longlong) {
    RaiseUnsupportedOperation(UnlockError);
}
// !FUNC 0x00434f90 END

// !FUNC 0x00435050 BEGIN
void CDSGZipStream::ReadBufferAt(longlong target) {
    uint index = static_cast<uint>(target / BlockSize);
    blockOffset = static_cast<longlong>(index) * BlockSize;
    blockPosition = static_cast<uint>(target - blockOffset);
    if (blockIndex == index)
        return;
    blockIndex = index;
    longlong remaining = blockTable->uncompressedSize - blockOffset;
    blockLength = static_cast<uint>(remaining < BlockSize ? remaining : BlockSize);
    const longlong* offsets = blockTable->offsets;
    uint storedSize = static_cast<uint>(offsets[index + 1] - offsets[index]);
    if (!storedSize)
        return;
    backingStream->Seek(baseOffset + offsets[index], SeekFromStart);
    if (storedSize != blockLength) {
        backingStream->ReadBytes(compressedBlock.get(), storedSize);
        blockLength += BufferPadding;
        if (Decompress(block.get(), compressedBlock.get(), &blockLength, storedSize) != Z_OK)
            _Globals::ThrowStreamErrorNoReturn(ReadError, this, 0);
    } else {
        backingStream->ReadBytes(block.get(), storedSize);
    }
}
// !FUNC 0x00435050 END

// !FUNC 0x00435140 BEGIN
void CDSGZipStream::WriteBuffer() {
    longlong* offsets = blockTable->offsets;
    backingStream->Seek(baseOffset + offsets[blockIndex], SeekFromStart);
    if (blockLength) {
        uint compressedSize = CompressedCapacity;
        if (Compress(compressedBlock.get(), block.get(), &compressedSize, blockLength) != Z_OK)
            _Globals::ThrowStreamErrorNoReturn(WriteError, this, 0);
        uint ratio = compressedSize * 100 / blockLength;
        if (ratio < CompressionThresholdPercent)
            backingStream->WriteBytes(compressedBlock.get(), compressedSize);
        else
            backingStream->WriteBytes(block.get(), blockLength);
    }
    ++blockIndex;
    offsets[blockIndex] = backingStream->TellPosition() - baseOffset;
    ++blockTable->offsetCount;
    blockPosition = 0;
    blockLength = 0;
    blockOffset += BlockSize;
}
// !FUNC 0x00435140 END

// !FUNC 0x00435220 BEGIN
void CDSGZipStream::ReadBytes(void* destination, uint size) {
    if (!blockTable)
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    if (blockOffset + blockPosition + size > blockTable->uncompressedSize)
        _Globals::ThrowStreamErrorNoReturn(ReadError, this, 0);
    uchar* out = static_cast<uchar*>(destination);
    while (size) {
        if (blockPosition == BlockSize)
            ReadBufferAt(blockOffset + BlockSize);
        uint available = blockLength - blockPosition;
        uint count = size > available ? available : size;
        memcpy(out, block.get() + blockPosition, count);
        blockPosition += count;
        size -= count;
        out += count;
    }
}
// !FUNC 0x00435220 END

// !FUNC 0x004352e0 BEGIN
void CDSGZipStream::WriteBytes(const void* source, uint count) {
    if (!blockTable)
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    const uchar* bytes = static_cast<const uchar*>(source);
    while (count) {
        if (blockLength == BlockSize)
            WriteBuffer();
        uint available = BlockSize - blockPosition;
        uint chunk = count > available ? available : count;
        memcpy(block.get() + blockPosition, bytes, chunk);
        blockLength += chunk;
        blockPosition += chunk;
        bytes += chunk;
        count -= chunk;
        blockTable->uncompressedSize += chunk;
    }
}
// !FUNC 0x004352e0 END

// !FUNC 0x00435360 BEGIN
longlong CDSGZipStream::GetSize() {
    if (!blockTable)
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    return blockTable->uncompressedSize;
}
// !FUNC 0x00435360 END

// !FUNC 0x00435390 BEGIN
longlong CDSGZipStream::TellPosition() {
    if (!blockTable)
        _Globals::ThrowStreamErrorNoReturn(ClosedError, this, 0);
    return blockOffset + blockPosition;
}
// !FUNC 0x00435390 END

// !FUNC 0x004353c0 BEGIN
void CDSGZipStream::Seek(longlong offset, int origin) {
    if (flags != Read || !blockTable)
        _Globals::ThrowStreamErrorNoReturn(SeekError, this, 0);
    longlong target;
    switch (origin) {
    case SeekFromStart:
        target = offset;
        break;
    case SeekFromCurrent:
        target = blockOffset + blockPosition + offset;
        break;
    case SeekFromEnd:
        target = blockTable->uncompressedSize - offset;
        break;
    }
    if (target < 0 || target > blockTable->uncompressedSize)
        _Globals::ThrowStreamErrorNoReturn(SeekError, this, 0);
    ReadBufferAt(target);
}
// !FUNC 0x004353c0 END

// !FUNC 0x004354a0 BEGIN
void CDSGZipStream::CloseInt() {
    if (!blockTable)
        return;
    if (flags == Write) {
        WriteBuffer();
        longlong indexOffset = blockTable->offsets[blockIndex];
        backingStream->Seek(baseOffset + sizeof(Signature), SeekFromStart);
        backingStream->WriteBytes(&indexOffset, sizeof(indexOffset));
        backingStream->Seek(baseOffset + indexOffset, SeekFromStart);

        backingStream->WriteBytes(&blockTable->uncompressedSize, sizeof(blockTable->uncompressedSize));
        uint indexSize = (blockIndex + 1) * sizeof(longlong);
        uint compressedSize = indexSize * 2 + CompressionOverhead;
        CDSHeapBuffer index(compressedSize);
        if (Compress(index.get(), blockTable->offsets, &compressedSize, indexSize) != Z_OK)
            _Globals::ThrowStreamErrorNoReturn(WriteError, this, 0);
        backingStream->WriteBytes(&compressedSize, sizeof(compressedSize));
        backingStream->WriteBytes(index.get(), compressedSize);
    }
    blockTable.Clear();
    backingStream.Clear();
}
// !FUNC 0x004354a0 END

// !FUNC 0x00435620 BEGIN
void* CDSGZipStream::CreateObject() {
    return new CDSGZipStream;
}
// !FUNC 0x00435620 END

// !FUNC 0x00435670 BEGIN
void CDSGZipStream::AllocateBuffers() {
    block.allocate(BlockSize + BufferPadding);
    compressedBlock.allocate(CompressedCapacity);
    blockPosition = 0;
    blockLength = 0;
    blockOffset = 0;
    blockIndex = NoBlock;
}
// !FUNC 0x00435670 END

// !FUNC 0x004356e0 BEGIN
void CDSGZipStream::Open(IDSStream* source, bool writing) {
    baseOffset = source->TellPosition();
    backingStream.Reset(source);
    source->AddRef();
    flags = writing ? Write : Read;
    blockTable.Reset(new CDSGZipStreamData);
    AllocateBuffers();

    uint compressedSize, indexSize;
    if (writing) {
        blockIndex = 0;
        uint magic = Signature;
        source->WriteBytes(&magic, sizeof(magic));
        longlong indexOffset = 0;
        source->WriteBytes(&indexOffset, sizeof(indexOffset));
        blockTable->offsets = static_cast<longlong*>(
            dsAllocator.Allocate(OffsetCapacity * sizeof(longlong)));
        blockTable->offsets[0] = sizeof(magic) + sizeof(indexOffset);
        blockTable->offsetCount = 1;
        blockTable->uncompressedSize = 0;
    } else {
        uint magic;
        source->ReadBytes(&magic, sizeof(magic));
        if (magic != Signature)
            _Globals::ThrowStreamErrorNoReturn(OpenError, this, 0);
        longlong indexOffset;
        source->ReadBytes(&indexOffset, sizeof(indexOffset));
        source->Seek(baseOffset + indexOffset, SeekFromStart);
        source->ReadBytes(&blockTable->uncompressedSize, sizeof(blockTable->uncompressedSize));
        uint blocks = static_cast<uint>((blockTable->uncompressedSize + BlockSize - 1) / BlockSize);
        blockTable->offsetCount = blocks + 2;
        backingStream->ReadBytes(&compressedSize, sizeof(compressedSize));
        CDSHeapBuffer index(compressedSize + BufferPadding);
        backingStream->ReadBytes(index.get(), compressedSize);
        indexSize = blockTable->offsetCount * sizeof(longlong);
        blockTable->offsets = static_cast<longlong*>(dsAllocator.Allocate(indexSize));
        if (Decompress(blockTable->offsets, index.get(), &indexSize, compressedSize) != Z_OK)
            _Globals::ThrowStreamErrorNoReturn(ReadError, this, 0);
        blockTable->offsets[blockTable->offsetCount - 1] = blockTable->offsets[blockTable->offsetCount - 2];
        ReadBufferAt(0);
    }
}
// !FUNC 0x004356e0 END

// !FUNC 0x00435960 BEGIN
CDSGZipStream::CDSGZipStream(IDSStream* source, bool writing) {
    try {
        Open(source, writing);
    } catch (CDSException*) {
        block.clear();
        compressedBlock.clear();
        backingStream.Clear();
        blockTable.Clear();
        throw;
    }
}
// !FUNC 0x00435960 END

// !FUNC 0x00435a20 BEGIN
void CDSGZipStream::InitClone(CDSGZipStream* other) {
    if (!other || other->flags != Read)
        _Globals::ThrowStreamErrorNoReturn(OpenError, this, 0);
    if (!other->blockTable)
        _Globals::ThrowStreamErrorNoReturn(ClosedError, other, 0);
    blockTable = static_cast<CDSGZipStreamData*>(other->blockTable);
    blockTable->AddRef();
    CDSObject* copy = static_cast<IDSClonable*>(
        other->backingStream->GetOwner()->CheckedCast(IDSClonable::InterfaceId))->Clone();
    if (backingStream)
        backingStream->Release();
    if (copy)
        backingStream = static_cast<IDSStream*>(copy->CheckedCast(streamInterface.id));
    baseOffset = other->baseOffset;
    flags = Read;
    AllocateBuffers();
    ReadBufferAt(0);
}
// !FUNC 0x00435a20 END

// !FUNC 0x00435ae0 BEGIN
CDSGZipStream::CDSGZipStream(CDSGZipStream* other) {
    try {
        InitClone(other);
    } catch (CDSException*) {
        block.clear();
        compressedBlock.clear();
        backingStream.Clear();
        blockTable.Clear();
        throw;
    }
}
// !FUNC 0x00435ae0 END

// !FUNC 0x00435ba0 BEGIN
CDSObject* CDSGZipStream::Clone() {
    return new CDSGZipStream(this);
}
// !FUNC 0x00435ba0 END

// !FUNC 0x0043bff0 BEGIN
void CDSGZipStream::LockRegion(longlong, longlong) {
    RaiseUnsupportedOperation(LockError);
}
// !FUNC 0x0043bff0 END

void CDSGZipStream::Flush() {
    RaiseUnsupportedOperation(FlushError);
}

void CDSGZipStream::SetSize(longlong) {
    RaiseUnsupportedOperation(SizeError);
}
