#include "IDSEventHandler.h"
#include "CDSClassRegistry.h"
#include "CDSAllocator.h"
#include <new>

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
    bool Push(const CDSEventRecord* event);
    bool PopDiscard();
    bool Pop(CDSEventRecord* event);
    CDSEventRecord* Peek(int offset);
};
C_ASSERT(sizeof(CDSQueue) == 0x10);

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

CDSClassRegistry IDSEventHandler::interfaceInfo(InterfaceId);
CDSQueue* IDSEventHandler::eventQueue;
int IDSEventHandler::handlerCount;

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

CDSClassRegistry* IDSEventHandler::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

bool IDSEventHandler::SendEvent(CDSEventRecord::Category category, ushort message, uint first, uint second) {
    if (!AcceptsEvent(category))
        return false;
    CDSEventRecord event;
    event.category = category;
    event.message = message;
    event.first = first;
    event.second = second;
    event.target = this;
    HandleEvent(&event);
    return true;
}

bool IDSEventHandler::DispatchEvent(CDSEventRecord* event) {
    if (!AcceptsEvent(event->category))
        return false;
    event->target = this;
    HandleEvent(event);
    return true;
}

bool IDSEventHandler::SendEventIfPresent(IDSEventHandler* target, CDSEventRecord::Category category,
                                          ushort message, uint first, uint second) {
    return target ? target->SendEvent(category, message, first, second) : false;
}

bool IDSEventHandler::PostEventIfPresent(IDSEventHandler* target, CDSEventRecord::Category category,
                                          ushort message, uint first, uint second) {
    return target ? target->PostEvent(category, message, first, second) : false;
}

bool IDSEventHandler::PostEvent(CDSEventRecord::Category category, ushort message, uint first, uint second) {
    if (!AcceptsEvent(category))
        return false;
    CDSEventRecord event;
    event.category = category;
    event.message = message;
    event.first = first;
    event.target = this;
    event.second = second;
    return eventQueue->Push(&event);
}

bool IDSEventHandler::PostEvent(CDSEventRecord* event) {
    if (!AcceptsEvent(event->category))
        return false;
    event->target = this;
    return eventQueue->Push(event);
}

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
