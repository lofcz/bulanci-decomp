#ifndef BULANCI_CDSQUEUE_H
#define BULANCI_CDSQUEUE_H

#include "CDSView.h"

class CDSQueue {
    CDSEventRecord* records;
    int capacity;
    int count;
    int head;

    // !DECL 0x0042ea40 BEGIN
    /* 42EA40 */ static void InitializeRecords(CDSEventRecord* records, uint count);
    // !DECL 0x0042ea40 END
    // !DECL 0x0042ee40 BEGIN
    /* 42EE40 */ void SetCapacity(int size);
    // !DECL 0x0042ee40 END

public:
    CDSQueue() : records(0), capacity(0), count(0), head(0) {}
    ~CDSQueue() { SetCapacity(0); }
    int GetCount() const { return count; }

    // !DECL 0x0042f5c0 BEGIN
    /* 42F5C0 */ bool Init(int newCapacity);
    // !DECL 0x0042f5c0 END
    // !DECL 0x0042ecf0 BEGIN
    /* 42ECF0 */ bool CDSQueue_Push(const CDSEventRecord* event);
    // !DECL 0x0042ecf0 END
    // !DECL 0x0042ed70 BEGIN
    /* 42ED70 */ bool PopDiscard();
    // !DECL 0x0042ed70 END
    // !DECL 0x0042eda0 BEGIN
    /* 42EDA0 */ bool Pop(CDSEventRecord* event);
    // !DECL 0x0042eda0 END
    // !DECL 0x0042ee20 BEGIN
    /* 42EE20 */ CDSEventRecord* Peek(int offset);
    // !DECL 0x0042ee20 END
    // !DECL 0x0042f410 BEGIN
    /* 42F410 */ static bool HasPendingEvent();
    // !DECL 0x0042f410 END
    // !DECL 0x0042f460 BEGIN
    /* 42F460 */ static void DispatchOneEvent();
    // !DECL 0x0042f460 END
};
STATIC_ASSERT(sizeof(CDSQueue) == 0x10);

#endif
