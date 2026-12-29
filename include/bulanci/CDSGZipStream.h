#pragma once

#include "CDSFilterStream.h"
#include "CDSGZipStreamData.h"
#include "CDSHeapBuffer.h"
#include <MMSystem.h>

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
        OffsetCapacity = 700 * 1024 * 1024 / BlockSize,
        NoBlock = -1
    };

    LONGLONG baseOffset;
    CDSStreamRef backingStream;
    CDSReference<CDSGZipStreamData> blockTable;
    CDSHeapBuffer block;
    CDSHeapBuffer compressedBlock;
    uint blockIndex;
    uint blockPosition;
    uint blockLength;
    LONGLONG blockOffset;

    static int Decompress(void* output, const void* input, uint* outputSize, uint inputSize);
    static int Compress(void* output, const void* input, uint* outputSize, uint inputSize);

public:
    enum { ClassId = 0x23, Signature = MAKEFOURCC('G', 'Z', 'I', 'P') };
    static ClassRegEntry classInfo;

    CDSGZipStream() {}
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    virtual void Close();
    virtual ~CDSGZipStream();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual CDsString GetStreamName();
    virtual void UnlockRegion(LONGLONG, LONGLONG);
    void ReadBufferAt(LONGLONG target);
    void WriteBuffer();
    virtual void ReadBytes(void* destination, uint size);
    virtual void WriteBytes(const void* source, uint count);
    virtual LONGLONG GetSize();
    virtual LONGLONG TellPosition();
    virtual void Seek(LONGLONG offset, int origin);
    void FinishStream();
    static void* CreateObject();
    void AllocateBuffers();
    void Open(IDSStream* source, bool writing);
    CDSGZipStream(IDSStream* source, bool writing);
    void InitClone(CDSGZipStream* other);
    CDSGZipStream(CDSGZipStream* other);
    virtual CDSObject* Clone();
    virtual void LockRegion(LONGLONG, LONGLONG);
    virtual void Flush();
    virtual void SetSize(LONGLONG);
};

C_ASSERT(sizeof(CDSGZipStream) == 0x48);
