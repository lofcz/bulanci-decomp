#include "CDSQueue.h"
#include "CDSAllocator.h"
#include <new>

void CDSQueue::InitializeRecords(CDSEventRecord* records, uint count) {
    while (count--) {
        new (records) CDSEventRecord;
        ++records;
    }
}

bool CDSQueue::Push(const CDSEventRecord* event) {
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

bool CDSQueue::PopDiscard() {
    if (count) {
        if (++head == capacity)
            head = 0;
        --count;
        return true;
    }
    return false;
}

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

CDSEventRecord* CDSQueue::Peek(int offset) {
    offset += head;
    if (offset >= capacity)
        offset -= capacity;
    return &records[offset];
}

inline void CDSQueue::ResizeStorage(int size) {
    records = static_cast<CDSEventRecord*>(dsAllocator.Reallocate(records, size * sizeof(*records)));
}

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

bool CDSQueue::Init(int newCapacity) {
    if (count == 0) {
        SetCapacity(newCapacity);
        head = 0;
        return true;
    }
    return false;
}

CDSQueue* IDSEventHandler::eventQueue;
int IDSEventHandler::handlerCount;

bool IDSEventHandler::HasPendingEvent() {
    if (!eventQueue)
        return false;
    int remaining = eventQueue->GetCount();
    while (remaining) {
        CDSQueue* queue = eventQueue;
        if (queue->Peek(0)->target)
            break;
        queue->PopDiscard();
        --remaining;
    }
    return remaining > 0;
}

void IDSEventHandler::DispatchOneEvent() {
    if (eventQueue && eventQueue->GetCount()) {
        CDSEventRecord event;
        eventQueue->Pop(&event);
        if (event.target)
            event.target->HandleEvent(&event);
    }
}

IDSEventHandler::IDSEventHandler() : eventMask(CDSEventRecord::Nothing) {
    if (!handlerCount++) {
        eventQueue = new CDSQueue;
        eventQueue->Init(CDSQueue::DefaultCapacity);
    }
}

IDSEventHandler::~IDSEventHandler() {
    int remaining = eventQueue->GetCount();
    while (remaining) {
        CDSEventRecord* event = eventQueue->Peek(--remaining);
        if (event->target == this)
            event->target = 0;
    }
    if (--handlerCount == 0) {
        delete eventQueue;
        eventQueue = 0;
    }
}
