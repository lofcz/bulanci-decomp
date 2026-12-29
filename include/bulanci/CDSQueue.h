#pragma once

#include "CDSView.h"

class CDSQueue {
    CDSEventRecord* records;
    int capacity;
    int count;
    int head;

    void ResizeStorage(int size);
    static void InitializeRecords(CDSEventRecord* records, uint count);
    void SetCapacity(int size);
public:
    enum { DefaultCapacity = 256 };
    CDSQueue() : records(0), capacity(0), count(0), head(0) {}
    ~CDSQueue() { SetCapacity(0); }
    int GetCount() const { return count; }

    bool Init(int newCapacity);
    bool CDSQueue_Push(const CDSEventRecord* event);
    bool PopDiscard();
    bool Pop(CDSEventRecord* event);
    CDSEventRecord* Peek(int offset);
    static bool HasPendingEvent();
    static void DispatchOneEvent();
};
STATIC_ASSERT(sizeof(CDSQueue) == 0x10);
