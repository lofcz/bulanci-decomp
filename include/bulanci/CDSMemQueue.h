#pragma once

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
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner() { return this; }
    int GetUsed() const { return used; }
    void Init(int increment);
    void Lock();
    void Unlock();
    void Read(void* destination, int length);
    void Skip(int length);
    void Reset();
    void Resize(int minimum);
    void Configure(int initialSize, int increment, bool synchronized);
    void Write(const void* data, int length);
    void AppendStream(IDSStream* stream, int length);
    CDSMemQueue();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSMemQueue();
    static void* __cdecl CreateObject();
};

STATIC_ASSERT(sizeof(CDSMemQueue) == 0x20);
