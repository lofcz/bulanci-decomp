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

    void CheckReadable(int length) const;

    void CommitWrite(int bytes) {
        writeIndex += bytes;
        used += bytes;
    }

    int ContiguousBytes(int index, int requested) const {
        const int available = capacity - index;
        return available > requested ? requested : available;
    }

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

    template<class T>
    void ReadValue(T& value) { Read(&value, sizeof(value)); }

    template<class T>
    void WriteValue(const T& value) { Write(&value, sizeof(value)); }

    CDSMemQueue();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSMemQueue();
    static void* __cdecl CreateObject();
};

C_ASSERT(sizeof(CDSMemQueue) == 0x20);
