#ifndef BULANCI_CDS_GZIP_STREAM_H
#define BULANCI_CDS_GZIP_STREAM_H

#include "CDSFilterStream.h"
#include "CDSGZipStreamData.h"
#include "CDSHeapBuffer.h"

class CDSGZipStream : public CDSObject, public IDSReferenced, public IDSStream, public IDSClonable {
    enum { BlockSize = 32768, CompressedCapacity = BlockSize * 5 / 4 + 12 };
    longlong baseOffset;
    CDSStreamRef stream;
    CDSStreamReference<CDSGZipStreamData> data;
    CDSHeapBuffer buffer;
    CDSHeapBuffer compressed;
    uint blockIndex;
    uint position;
    uint length;
    longlong blockOffset;

    // !DECL 0x00434e30 BEGIN
    /* 434E30 */ static int Decompress(void* output, const void* input, uint* outputSize, uint inputSize);
    // !DECL 0x00434e30 END
    // !DECL 0x00434ee0 BEGIN
    /* 434EE0 */ static int Compress(void* output, const void* input, uint* outputSize, uint inputSize);
    // !DECL 0x00434ee0 END

public:
    CDSGZipStream() {}
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    // !DECL 0x00409030 BEGIN
    /* 409030 */ virtual void Close();
    // !DECL 0x00409030 END
    // !DECL 0x004098a0 BEGIN
    /* 4098A0 */ virtual ~CDSGZipStream();
    // !DECL 0x004098a0 END
    // !DECL 0x00409960 BEGIN
    /* 409960 */ virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00409960 END
    // !DECL 0x004099b0 BEGIN
    /* 4099B0 */ virtual CDsString GetStreamName();
    // !DECL 0x004099b0 END
    // !DECL 0x00434f90 BEGIN
    /* 434F90 */ virtual void UnlockRegion(longlong, longlong);
    // !DECL 0x00434f90 END
    // !DECL 0x00435050 BEGIN
    /* 435050 */ void ReadBufferAt(longlong target);
    // !DECL 0x00435050 END
    // !DECL 0x00435140 BEGIN
    /* 435140 */ void WriteBuffer();
    // !DECL 0x00435140 END
    // !DECL 0x00435220 BEGIN
    /* 435220 */ virtual void ReadBytes(void* destination, uint size);
    // !DECL 0x00435220 END
    // !DECL 0x004352e0 BEGIN
    /* 4352E0 */ virtual void WriteBytes(const void* source, uint count);
    // !DECL 0x004352e0 END
    // !DECL 0x00435360 BEGIN
    /* 435360 */ virtual longlong GetSize();
    // !DECL 0x00435360 END
    // !DECL 0x00435390 BEGIN
    /* 435390 */ virtual longlong TellPosition();
    // !DECL 0x00435390 END
    // !DECL 0x004353c0 BEGIN
    /* 4353C0 */ virtual void Seek(longlong offset, int origin);
    // !DECL 0x004353c0 END
    // !DECL 0x004354a0 BEGIN
    /* 4354A0 */ void CloseInt();
    // !DECL 0x004354a0 END
    // !DECL 0x00435620 BEGIN
    /* 435620 */ static void* CreateObject();
    // !DECL 0x00435620 END
    // !DECL 0x00435670 BEGIN
    /* 435670 */ void AllocateBuffers();
    // !DECL 0x00435670 END
    // !DECL 0x004356e0 BEGIN
    /* 4356E0 */ void Open(IDSStream* source, bool writing);
    // !DECL 0x004356e0 END
    // !DECL 0x00435960 BEGIN
    /* 435960 */ CDSGZipStream(IDSStream* source, bool writing);
    // !DECL 0x00435960 END
    // !DECL 0x00435a20 BEGIN
    /* 435A20 */ void InitClone(CDSGZipStream* other);
    // !DECL 0x00435a20 END
    // !DECL 0x00435ae0 BEGIN
    /* 435AE0 */ CDSGZipStream(CDSGZipStream* other);
    // !DECL 0x00435ae0 END
    // !DECL 0x00435ba0 BEGIN
    /* 435BA0 */ virtual CDSObject* Clone();
    // !DECL 0x00435ba0 END
    // !DECL 0x0043bff0 BEGIN
    /* 43BFF0 */ virtual void LockRegion(longlong, longlong);
    // !DECL 0x0043bff0 END
    virtual void Flush();
    virtual void SetSize(longlong);
};

STATIC_ASSERT(sizeof(CDSGZipStream) == 0x48);

#endif
