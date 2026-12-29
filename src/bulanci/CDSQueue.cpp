#include "CDSQueue.h"
#include "CDSAllocator.h"
#include "_Globals.h"
#include <new>

// !FUNC 0x0042ea40 BEGIN
void CDSQueue::InitializeRecords(CDSEventRecord* records, uint count) {
    while (count--) {
        new (records) CDSEventRecord;
        ++records;
    }
}
// !FUNC 0x0042ea40 END

// !FUNC 0x0042ecf0 BEGIN
bool CDSQueue::CDSQueue_Push(const CDSEventRecord* event) {
    if (count < capacity) {
        int tail = head + count;
        if (tail >= capacity)
            tail -= capacity;
        records[tail] = *event;
        ++count;
        return true;
    }
    return false;
}
// !FUNC 0x0042ecf0 END

// !FUNC 0x0042ed70 BEGIN
bool CDSQueue::PopDiscard() {
    if (count) {
        if (++head == capacity)
            head = 0;
        --count;
        return true;
    }
    return false;
}
// !FUNC 0x0042ed70 END

// !FUNC 0x0042eda0 BEGIN
bool CDSQueue::Pop(CDSEventRecord* event) {
    if (count) {
        int index = head++;
        *event = records[index];
        if (head == capacity)
            head = 0;
        --count;
        return true;
    }
    return false;
}
// !FUNC 0x0042eda0 END

// !FUNC 0x0042ee20 BEGIN
CDSEventRecord* CDSQueue::Peek(int offset) {
    offset += head;
    if (offset >= capacity)
        offset -= capacity;
    return &records[offset];
}
// !FUNC 0x0042ee20 END

inline void CDSQueue::ResizeStorage(int size) {
    records = static_cast<CDSEventRecord*>(DAT_004b7c94.Reallocate(records, size * sizeof(*records)));
}

// !FUNC 0x0042ee40 BEGIN
void CDSQueue::SetCapacity(int size) {
    if (size > capacity) {
        ResizeStorage(size);
        InitializeRecords(records + capacity, size - capacity);
        capacity = size;
    } else if (size < capacity) {
        ResizeStorage(size);
        capacity = size;
    }
}
// !FUNC 0x0042ee40 END

// !FUNC 0x0042f5c0 BEGIN
bool CDSQueue::Init(int newCapacity) {
    if (count == 0) {
        SetCapacity(newCapacity);
        head = 0;
        return true;
    }
    return false;
}
// !FUNC 0x0042f5c0 END

// !FUNC 0x0042f410 BEGIN
bool CDSQueue::HasPendingEvent() {
    if (!DAT_004b7bf0)
        return false;
    int remaining = DAT_004b7bf0->count;
    while (remaining) {
        CDSQueue* queue = DAT_004b7bf0;
        if (queue->Peek(0)->target)
            break;
        queue->PopDiscard();
        --remaining;
    }
    return remaining > 0;
}
// !FUNC 0x0042f410 END

// !FUNC 0x0042f460 BEGIN
void CDSQueue::DispatchOneEvent() {
    if (DAT_004b7bf0 && DAT_004b7bf0->count) {
        CDSEventRecord event;
        DAT_004b7bf0->Pop(&event);
        if (event.target)
            event.target->CDSView_DispatchEvent(&event);
    }
}
// !FUNC 0x0042f460 END

CDSQueue* DAT_004b7bf0;
int IDSEventHandler::handlerCount;

// !FUNC 0x0042f640 BEGIN
IDSEventHandler::IDSEventHandler() : eventMask(0) {
    if (!handlerCount++) {
        DAT_004b7bf0 = new CDSQueue;
        DAT_004b7bf0->Init(CDSQueue::DefaultCapacity);
    }
}
// !FUNC 0x0042f640 END

// !FUNC 0x0042f690 BEGIN
IDSEventHandler::~IDSEventHandler() {
    int remaining = DAT_004b7bf0->GetCount();
    while (remaining) {
        CDSEventRecord* event = DAT_004b7bf0->Peek(--remaining);
        if (event->target == this)
            event->target = 0;
    }
    if (--handlerCount == 0) {
        delete DAT_004b7bf0;
        DAT_004b7bf0 = 0;
    }
}
// !FUNC 0x0042f690 END
