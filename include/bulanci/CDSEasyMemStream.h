#ifndef BULANCI_CDS_EASY_MEM_STREAM_H
#define BULANCI_CDS_EASY_MEM_STREAM_H

#include "IDSStream.h"
#include "CDSHeapBuffer.h"

class CDSEasyMemStream : public CDSObject, public IDSReferenced, public IDSStream {
    int position;
    int size;
    int capacity;
    int growth;
    int bufferStart;
    CDSHeapBuffer buffer;

public:
    enum { ClassId = 0x27, FixedCapacity = 0 };

    CDSEasyMemStream() {}
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { ReleaseRef(); }
    virtual void Flush() {}

    // !DECL 0x00409170 BEGIN
    CDSEasyMemStream(int initialCapacity, int growthStep);
    // !DECL 0x00409170 END
    // !DECL 0x004091f0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004091f0 END
    // !DECL 0x00409200 BEGIN
    virtual void Close();
    // !DECL 0x00409200 END
    // !DECL 0x00409220 BEGIN
    virtual longlong GetSize();
    // !DECL 0x00409220 END
    // !DECL 0x00409230 BEGIN
    virtual longlong TellPosition();
    // !DECL 0x00409230 END
    // !DECL 0x004307f0 BEGIN
    virtual void ReadBytes(void* data, uint count);
    // !DECL 0x004307f0 END
    // !DECL 0x004308c0 BEGIN
    virtual void WriteBytes(const void* data, uint count);
    // !DECL 0x004308c0 END
    // !DECL 0x00430980 BEGIN
    virtual void Seek(longlong offset, int origin);
    // !DECL 0x00430980 END
    // !DECL 0x004309f0 BEGIN
    virtual void SetSize(longlong length);
    // !DECL 0x004309f0 END
    // !DECL 0x00409240 BEGIN
    // !DECL 0x00409240 END
    // !DECL 0x00409250 BEGIN
    // !DECL 0x00409250 END
    // !DECL 0x00409270 BEGIN
    virtual ~CDSEasyMemStream();
    // !DECL 0x00409270 END
    // !DECL 0x004092f0 BEGIN
    // !DECL 0x004092f0 END
    // !DECL 0x004306c0 BEGIN
    void ReleaseBackingBuffer();
    // !DECL 0x004306c0 END
    // !DECL 0x004306e0 BEGIN
    void CDSEasyMemStream_EnsureCapacity(int required);
    // !DECL 0x004306e0 END
    // !DECL 0x00430a40 BEGIN
    virtual CDsString GetStreamName();
    // !DECL 0x00430a40 END
    // !DECL 0x00430a70 BEGIN
    uchar* GetBuffer();
    // !DECL 0x00430a70 END
    // !DECL 0x00430c50 BEGIN
    static void* CreateObject();
    // !DECL 0x00430c50 END
    // !DECL 0x00430d60 BEGIN
    void CDSEasyMemStream_InitBackingBuffer(int initialCapacity, int growthStep);
    // !DECL 0x00430d60 END
    // !DECL 0x00430db0 BEGIN
    virtual void LockRegion(longlong offset, longlong length);
    // !DECL 0x00430db0 END
    // !DECL 0x00430dc0 BEGIN
    virtual void UnlockRegion(longlong offset, longlong length);
    // !DECL 0x00430dc0 END
};

STATIC_ASSERT(sizeof(CDSEasyMemStream) == 0x2c);

#endif
