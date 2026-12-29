#include "CDSQueue.h"
#include "_Globals.h"

// Q14: Both queue operations copy the message as a word and as two bytes.
// Leave the unused word after category and the alignment padding untouched.
static inline void CopyEvent(CDSEventRecord& destination, const CDSEventRecord& source) {
    destination.target = source.target;
    destination.category = source.category;
    destination.message = source.message;
    destination.first = source.first;
    destination.second = source.second;
    destination.keyboard.key = source.keyboard.key;
    destination.keyboard.systemKey = source.keyboard.systemKey;
    destination.message = source.message;
    destination.first = source.first;
    destination.second = source.second;
}

// !FUNC 0x0042ea40 BEGIN
/* 42EA40-42EA65 00025 */
void CDSQueue::InitializeRecords(CDSEventRecord* records, uint count) {
    while (count--) {
        if (records) {
            records->first = 0;
            records->second = 0;
        }
        ++records;
    }
}
// !FUNC 0x0042ea40 END

// !FUNC 0x0042ecf0 BEGIN
/* 42ECF0-42ED68 00078 */
bool CDSQueue::CDSQueue_Push(const CDSEventRecord* event) {
    if (count < capacity) {
        int tail = head + count;
        if (tail >= capacity)
            tail -= capacity;
        CopyEvent(records[tail], *event);
        ++count;
        return true;
    }
    return false;
}
// !FUNC 0x0042ecf0 END

// !FUNC 0x0042ed70 BEGIN
/* 42ED70-42ED96 00026 */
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
/* 42EDA0-42EE20 00080 */
bool CDSQueue::Pop(CDSEventRecord* event) {
    if (count) {
        int index = head++;
        CopyEvent(*event, records[index]);
        if (head == capacity)
            head = 0;
        --count;
        return true;
    }
    return false;
}
// !FUNC 0x0042eda0 END

// !FUNC 0x0042ee20 BEGIN
/* 42EE20-42EE3B 0001B */
CDSEventRecord* CDSQueue::Peek(int offset) {
    offset += head;
    if (offset >= capacity)
        offset -= capacity;
    return &records[offset];
}
// !FUNC 0x0042ee20 END

// !FUNC 0x0042ee40 BEGIN
/* 42EE40-42EEA6 00066 */
void CDSQueue::SetCapacity(int size) {
    _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
    if (size > capacity) {
        records = static_cast<CDSEventRecord*>(allocator->Runtime_ReallocOrThrow(records, size * sizeof(CDSEventRecord)));
        InitializeRecords(records + capacity, size - capacity);
        capacity = size;
    } else if (size < capacity) {
        records = static_cast<CDSEventRecord*>(allocator->Runtime_ReallocOrThrow(records, size * sizeof(CDSEventRecord)));
        capacity = size;
    }
}
// !FUNC 0x0042ee40 END

// !FUNC 0x0042f5c0 BEGIN
/* 42F5C0-42F5E6 00026 */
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
/* 42F410-42F45A 0004A */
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
/* 42F460-42F4A2 00042 */
void CDSQueue::DispatchOneEvent() {
    if (DAT_004b7bf0 && DAT_004b7bf0->count) {
        CDSEventRecord event;
        event.first = 0;
        event.second = 0;
        DAT_004b7bf0->Pop(&event);
        if (event.target)
            event.target->CDSView_DispatchEvent(&event);
    }
}
// !FUNC 0x0042f460 END

int IDSEventHandler::handlerCount;

// !FUNC 0x0042f640 BEGIN
/* 42F640-42F690 00050 */
IDSEventHandler::IDSEventHandler() : eventMask(0) {
    if (!handlerCount++) {
        DAT_004b7bf0 = new CDSQueue;
        DAT_004b7bf0->Init(256);
    }
}
// !FUNC 0x0042f640 END

// !FUNC 0x0042f690 BEGIN
/* 42F690-42F6F0 00060 */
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
