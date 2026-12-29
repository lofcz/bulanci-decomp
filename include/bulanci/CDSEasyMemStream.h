#pragma once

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

    CDSEasyMemStream(int initialCapacity, int growthStep);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void Close();
    virtual longlong GetSize();
    virtual longlong TellPosition();
    virtual void ReadBytes(void* data, uint count);
    virtual void WriteBytes(const void* data, uint count);
    virtual void Seek(longlong offset, int origin);
    virtual void SetSize(longlong length);
    virtual ~CDSEasyMemStream();
    void ReleaseBackingBuffer();
    void CDSEasyMemStream_EnsureCapacity(int required);
    virtual CDsString GetStreamName();
    uchar* GetBuffer();
    static void* CreateObject();
    void CDSEasyMemStream_InitBackingBuffer(int initialCapacity, int growthStep);
    virtual void LockRegion(longlong offset, longlong length);
    virtual void UnlockRegion(longlong offset, longlong length);
};

STATIC_ASSERT(sizeof(CDSEasyMemStream) == 0x2c);
