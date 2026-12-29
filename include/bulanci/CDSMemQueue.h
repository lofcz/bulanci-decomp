#ifndef BULANCI_CDS_MEM_QUEUE_H
#define BULANCI_CDS_MEM_QUEUE_H

#include "CDSObject.h"
#include "CDSHeapBuffer.h"
#include "IDSStream.h"

class CDSCriticalSection;

class CDSMemQueue : public CDSObject {
    friend class CDSQueueStream;

    enum { DefaultGrowth = 1024 };

    int readIndex;
    int writeIndex;
    int capacity;
    int used;
    int growth;
    CDSCriticalSection* criticalSection;
    CDSHeapBuffer buffer;

public:
    enum { ClassId = 0x46 };

    virtual CDSObject* GetOwner() { return this; }
    int GetUsed() const { return used; }
    // !DECL 0x0043c1d0 BEGIN
    void Init(int increment);
    // !DECL 0x0043c1d0 END
    // !DECL 0x0043c1f0 BEGIN
    void Lock();
    // !DECL 0x0043c1f0 END
    // !DECL 0x0043c200 BEGIN
    void Unlock();
    // !DECL 0x0043c200 END
    // !DECL 0x0043c210 BEGIN
    void Read(void* destination, int length);
    // !DECL 0x0043c210 END
    // !DECL 0x0043c2e0 BEGIN
    void Skip(int length);
    // !DECL 0x0043c2e0 END
    // !DECL 0x0043c380 BEGIN
    void Reset();
    // !DECL 0x0043c380 END
    // !DECL 0x0043c450 BEGIN
    void Resize(int minimum);
    // !DECL 0x0043c450 END
    // !DECL 0x0043c590 BEGIN
    void Configure(int initialSize, int increment, bool synchronized);
    // !DECL 0x0043c590 END
    // !DECL 0x0043c620 BEGIN
    void Write(const void* data, int length);
    // !DECL 0x0043c620 END
    // !DECL 0x0043c6f0 BEGIN
    void AppendStream(IDSStream* stream, int length);
    // !DECL 0x0043c6f0 END
    // !DECL 0x0043c3a0 BEGIN
    CDSMemQueue();
    // !DECL 0x0043c3a0 END
    // !DECL 0x0043c3c0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0043c3c0 END
    // !DECL 0x0043c3d0 BEGIN
    virtual ~CDSMemQueue();
    // !DECL 0x0043c3d0 END
    // !DECL 0x0043c550 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0043c550 END
    // !DECL 0x0043c570 BEGIN
    // !DECL 0x0043c570 END
};

STATIC_ASSERT(sizeof(CDSMemQueue) == 0x20);

#endif
