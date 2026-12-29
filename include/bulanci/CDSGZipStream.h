#ifndef BULANCI_CDS_GZIP_STREAM_H
#define BULANCI_CDS_GZIP_STREAM_H

#include "CDSFilterStream.h"
#include "CDSGZipStreamData.h"
#include "CDSHeapBuffer.h"

class CDSGZipStream : public CDSObject, public IDSReferenced, public IDSStream, public IDSClonable {
    enum {
        BlockSize = 32 * 1024,
        BufferPadding = 64,
        CompressionOverhead = 12,
        CompressedCapacity = BlockSize * 5 / 4 + CompressionOverhead,
        CompressionThresholdPercent = 80,
        OffsetCapacity = 22400,
        NoBlock = -1
    };

    longlong baseOffset;
    CDSStreamRef backingStream;
    CDSStreamReference<CDSGZipStreamData> blockTable;
    CDSHeapBuffer block;
    CDSHeapBuffer compressedBlock;
    uint blockIndex;
    uint blockPosition;
    uint blockLength;
    longlong blockOffset;

    // !DECL 0x00434e30 BEGIN
    static int Decompress(void* output, const void* input, uint* outputSize, uint inputSize);
    // !DECL 0x00434e30 END
    // !DECL 0x00434ee0 BEGIN
    static int Compress(void* output, const void* input, uint* outputSize, uint inputSize);
    // !DECL 0x00434ee0 END

public:
    enum { ClassId = 0x23, Signature = 0x50495a47 };

    CDSGZipStream() {}
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    // !DECL 0x00409030 BEGIN
    virtual void Close();
    // !DECL 0x00409030 END
    // !DECL 0x004098a0 BEGIN
    virtual ~CDSGZipStream();
    // !DECL 0x004098a0 END
    // !DECL 0x00409960 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00409960 END
    // !DECL 0x004099b0 BEGIN
    virtual CDsString GetStreamName();
    // !DECL 0x004099b0 END
    // !DECL 0x00434f90 BEGIN
    virtual void UnlockRegion(longlong, longlong);
    // !DECL 0x00434f90 END
    // !DECL 0x00435050 BEGIN
    void ReadBufferAt(longlong target);
    // !DECL 0x00435050 END
    // !DECL 0x00435140 BEGIN
    void WriteBuffer();
    // !DECL 0x00435140 END
    // !DECL 0x00435220 BEGIN
    virtual void ReadBytes(void* destination, uint size);
    // !DECL 0x00435220 END
    // !DECL 0x004352e0 BEGIN
    virtual void WriteBytes(const void* source, uint count);
    // !DECL 0x004352e0 END
    // !DECL 0x00435360 BEGIN
    virtual longlong GetSize();
    // !DECL 0x00435360 END
    // !DECL 0x00435390 BEGIN
    virtual longlong TellPosition();
    // !DECL 0x00435390 END
    // !DECL 0x004353c0 BEGIN
    virtual void Seek(longlong offset, int origin);
    // !DECL 0x004353c0 END
    // !DECL 0x004354a0 BEGIN
    void CloseInt();
    // !DECL 0x004354a0 END
    // !DECL 0x00435620 BEGIN
    static void* CreateObject();
    // !DECL 0x00435620 END
    // !DECL 0x00435670 BEGIN
    void AllocateBuffers();
    // !DECL 0x00435670 END
    // !DECL 0x004356e0 BEGIN
    void Open(IDSStream* source, bool writing);
    // !DECL 0x004356e0 END
    // !DECL 0x00435960 BEGIN
    CDSGZipStream(IDSStream* source, bool writing);
    // !DECL 0x00435960 END
    // !DECL 0x00435a20 BEGIN
    void InitClone(CDSGZipStream* other);
    // !DECL 0x00435a20 END
    // !DECL 0x00435ae0 BEGIN
    CDSGZipStream(CDSGZipStream* other);
    // !DECL 0x00435ae0 END
    // !DECL 0x00435ba0 BEGIN
    virtual CDSObject* Clone();
    // !DECL 0x00435ba0 END
    // !DECL 0x0043bff0 BEGIN
    virtual void LockRegion(longlong, longlong);
    // !DECL 0x0043bff0 END
    virtual void Flush();
    virtual void SetSize(longlong);
};

STATIC_ASSERT(sizeof(CDSGZipStream) == 0x48);

#endif
