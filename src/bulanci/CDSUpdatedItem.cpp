#include "CDSUpdatedItem.h"
#include "CDSClassRegistry.h"
#include "CDSAllocator.h"

// !PROLOGUE BEGIN
#include "_Globals.h"

static inline uint SchedulerTimeMs() {
    return elapsedMilliseconds;
}
// !PROLOGUE END

CDSCollection* updatedItems;
uint updateClientCount;

// !FUNC 0x0047c8d0 BEGIN
ClassRegEntry updatedItemClass(CDSUpdatedItem::ClassId, &objectClass, CDSUpdatedItem::CreateObject);
// !FUNC 0x0047c8d0 END

// !FUNC 0x0047e6e0 BEGIN
// !FUNC 0x0047e6e0 END

// !FUNC 0x0042eee0 BEGIN
void* CDSUpdatedItem::CreateObject() {
    return new CDSUpdatedItem;
}
// !FUNC 0x0042eee0 END

void IDSUpdated::BeforeTimerScan() {}

// !FUNC 0x004033b0 BEGIN
bool IDSUpdated::Scheduler_IsSlotSuspended(uint index) {
    return (Scheduler_GetEventSlot(index)->flags & EventSlot::Suspended) == EventSlot::Suspended;
}
// !FUNC 0x004033b0 END

// !FUNC 0x0042ea70 BEGIN
ClassRegEntry* CDSUpdatedItem::GetObjectClassTable() {
    return &updatedItemClass;
}
// !FUNC 0x0042ea70 END

// !FUNC 0x0042f060 BEGIN
IDSUpdated::IDSUpdated() {
    if (!updatedItems)
        updatedItems = new CDSCollection;
    registration.owner = this;
    int vacancy = updatedItems->count;
    while (vacancy--) {
        if (!updatedItems->items[vacancy])
            break;
    }
    if (vacancy == -1)
        updatedItems->CDSCollection_InsertKeyed(&registration, 0, true);
    else
        updatedItems->items[vacancy] = &registration;
    ++updateClientCount;
    dispatching = false;
}
// !FUNC 0x0042f060 END

// !FUNC 0x0042f140 BEGIN
IDSUpdated::~IDSUpdated() {
    Scheduler_ClearSlots();
    int index = updatedItems->CDSCollection_FindKeyIndex(&registration, 0);
    updatedItems->items[index] = 0;
    if (--updateClientCount == 0) {
        updatedItems->ReleaseObject();
        updatedItems = 0;
    }
}
// !FUNC 0x0042f140 END

// !FUNC 0x0042eaa0 BEGIN
bool IDSUpdated::Scheduler_IsSlotLive(uint index) {
    if (index >= slots.count)
        return false;
    return slots.entries[index] != 0;
}
// !FUNC 0x0042eaa0 END

inline void IDSUpdated::FreeSlot(uint index) {
    dsAllocator.Free(slots.entries[index]);
    slots.entries[index] = 0;
}

// !FUNC 0x0042eac0 BEGIN
void IDSUpdated::Scheduler_FreeSlotIfLive(uint index) {
    if (Scheduler_IsSlotLive(index))
        FreeSlot(index);
}
// !FUNC 0x0042eac0 END

// !FUNC 0x0042eb00 BEGIN
void IDSUpdated::Scheduler_ClearSlots() {
    for (uint index = slots.count; index; )
        Scheduler_FreeSlotIfLive(--index);
    slots.CDSPtrSlotVec_Resize(0);
}
// !FUNC 0x0042eb00 END

// !FUNC 0x0042eb30 BEGIN
void IDSUpdated::Scheduler_DispatchDueEvents() {
    for (uint index = slots.count; index; ) {
        EventSlot* slot = SlotAt(--index);
        if (!slot)
            continue;
        while (!slot->IsSuspended() && slot->lastFireMs + slot->delayMs <= SchedulerTimeMs()) {
            slot->lastFireMs += slot->delayMs;
            OnTimer(index);
            if (!(slot->flags & EventSlot::Repeat)) {
                FreeSlot(index);
                break;
            }
        }
    }
}
// !FUNC 0x0042eb30 END

// !FUNC 0x0042ebb0 BEGIN
void IDSUpdated::Scheduler_EnsureCapacity(uint count) {
    int firstNewSlot = slots.count;
    if (count > slots.count) {
        slots.CDSPtrSlotVec_Resize(count);
        for (; firstNewSlot < static_cast<int>(count); ++firstNewSlot)
            slots.entries[firstNewSlot] = 0;
    }
}
// !FUNC 0x0042ebb0 END

// !FUNC 0x0042ebf0 BEGIN
void IDSUpdated::Scheduler_PulseTasks() {
    if (!updatedItems)
        return;
    for (uint i = updatedItems->count; i != 0; ) {
        --i;
        if (!updatedItems)
            break;
        CDSUpdatedItem* item = static_cast<CDSUpdatedItem*>(updatedItems->items[i]);
        if (item) {
            item->owner->dispatching = true;
            item->owner->Scheduler_DispatchDueEvents();
            item->owner->dispatching = false;
        }
    }
}
// !FUNC 0x0042ebf0 END

// !FUNC 0x0042f1e0 BEGIN
IDSUpdated::EventSlot* IDSUpdated::Scheduler_GetEventSlot(uint index) {
    if (Scheduler_IsSlotLive(index))
        return SlotAt(index);
    return 0;
}
// !FUNC 0x0042f1e0 END

// !FUNC 0x0042f210 BEGIN
IDSUpdated::EventSlot* IDSUpdated::Scheduler_RegisterEventSlot(uint index, uint delayMs, uint flags) {
    if (index == EventSlot::Append)
        index = slots.count;
    Scheduler_EnsureCapacity(index + 1);
    Scheduler_FreeSlotIfLive(index);
    void*& entry = slots.entries[index];
    EventSlot* slot = static_cast<EventSlot*>(dsAllocator.Allocate(sizeof(EventSlot)));
    entry = slot;
    slot->lastFireMs = (flags & EventSlot::TrackTime) ? SchedulerTimeMs() : 0;
    slot->delayMs = delayMs;
    slot->flags = flags;
    slot->suspendDepth = 0;
    if (flags & EventSlot::Suspended)
        slot->suspendDepth = 1;
    slot->owner = this;
    slot->index = index;
    slot->userData = 0;
    return slot;
}
// !FUNC 0x0042f210 END

// !FUNC 0x0042f290 BEGIN
void IDSUpdated::Scheduler_SetEventLastFireMs(uint index, int timeMs) {
    if (Scheduler_IsSlotLive(index)) {
        if (timeMs == EventSlot::Now)
            timeMs = SchedulerTimeMs();
        Scheduler_GetEventSlot(index)->lastFireMs = timeMs;
    }
}
// !FUNC 0x0042f290 END

// !FUNC 0x0042f2d0 BEGIN
void IDSUpdated::Scheduler_SetEventDelayMs(uint index, uint delayMs) {
    if (Scheduler_IsSlotLive(index))
        Scheduler_GetEventSlot(index)->delayMs = delayMs;
}
// !FUNC 0x0042f2d0 END

// !FUNC 0x0042f300 BEGIN
void IDSUpdated::Scheduler_SuspendSlot(uint index) {
    if (Scheduler_IsSlotLive(index)) {
        EventSlot* slot = Scheduler_GetEventSlot(index);
        slot->flags |= EventSlot::Suspended;
        ++slot->suspendDepth;
    }
}
// !FUNC 0x0042f300 END

// !FUNC 0x0042f330 BEGIN
void IDSUpdated::Scheduler_ResumeSlot(uint index, int startMs) {
    if (!Scheduler_IsSlotLive(index))
        return;
    EventSlot* slot = Scheduler_GetEventSlot(index);
    if ((slot->flags & EventSlot::Suspended) && --slot->suspendDepth == 0) {
        slot->flags &= ~EventSlot::Suspended;
        if (slot->flags & EventSlot::TrackTime) {
            if (startMs == EventSlot::Now)
                slot->lastFireMs = SchedulerTimeMs();
            else
                slot->lastFireMs += SchedulerTimeMs() - startMs;
        }
    }
}
// !FUNC 0x0042f330 END

