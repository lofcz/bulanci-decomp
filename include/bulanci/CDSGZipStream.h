#pragma once

#include "CDSFilterStream.h"
#include "CDSGZipStreamData.h"
#include "CDSHeapBuffer.h"

class CDSGZipStream : public CDSObject, public IDSReferenced, public IDSStream, public IDSClonable {
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink streamLink;
    static CDSInterfaceLink clonableLink;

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
    CDSReference<CDSGZipStreamData> blockTable;
    CDSHeapBuffer block;
    CDSHeapBuffer compressedBlock;
    uint blockIndex;
    uint blockPosition;
    uint blockLength;
    longlong blockOffset;

    static int Decompress(void* output, const void* input, uint* outputSize, uint inputSize);
    static int Compress(void* output, const void* input, uint* outputSize, uint inputSize);
public:
    enum { ClassId = 0x23, Signature = 0x50495a47 };
    static ClassRegEntry classInfo;

    CDSGZipStream() {}
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    virtual void Close();
    virtual ~CDSGZipStream();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual CDsString GetStreamName();
    virtual void UnlockRegion(longlong, longlong);
    void ReadBufferAt(longlong target);
    void WriteBuffer();
    virtual void ReadBytes(void* destination, uint size);
    virtual void WriteBytes(const void* source, uint count);
    virtual longlong GetSize();
    virtual longlong TellPosition();
    virtual void Seek(longlong offset, int origin);
    void FinishStream();
    static void* CreateObject();
    void AllocateBuffers();
    void Open(IDSStream* source, bool writing);
    CDSGZipStream(IDSStream* source, bool writing);
    void InitClone(CDSGZipStream* other);
    CDSGZipStream(CDSGZipStream* other);
    virtual CDSObject* Clone();
    virtual void LockRegion(longlong, longlong);
    virtual void Flush();
    virtual void SetSize(longlong);
};

STATIC_ASSERT(sizeof(CDSGZipStream) == 0x48);
