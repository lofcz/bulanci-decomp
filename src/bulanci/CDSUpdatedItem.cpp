#include "CDSUpdatedItem.h"
#include "CDSClassRegistry.h"
#include "CDSAllocator.h"
#include "_Globals.h"

static inline uint SchedulerTimeMs() {
    return elapsedMilliseconds;
}

CDSCollection* updatedItems;
uint updateClientCount;

ClassRegEntry updatedItemClass(CDSUpdatedItem::ClassId, &objectClass, CDSUpdatedItem::CreateObject);

void* CDSUpdatedItem::CreateObject() {
    return new CDSUpdatedItem;
}

void IDSUpdated::BeforeTimerScan() {}

bool IDSUpdated::Scheduler_IsSlotSuspended(uint index) {
    return (Scheduler_GetEventSlot(index)->flags & EventSlot::Suspended) == EventSlot::Suspended;
}

ClassRegEntry* CDSUpdatedItem::GetObjectClassTable() {
    return &updatedItemClass;
}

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

IDSUpdated::~IDSUpdated() {
    Scheduler_ClearSlots();
    int index = updatedItems->CDSCollection_FindKeyIndex(&registration, 0);
    updatedItems->items[index] = 0;
    if (--updateClientCount == 0) {
        updatedItems->ReleaseObject();
        updatedItems = 0;
    }
}

bool IDSUpdated::Scheduler_IsSlotLive(uint index) {
    if (index >= slots.count)
        return false;
    return slots.entries[index] != 0;
}

inline void IDSUpdated::FreeSlot(uint index) {
    dsAllocator.Free(slots.entries[index]);
    slots.entries[index] = 0;
}

void IDSUpdated::Scheduler_FreeSlotIfLive(uint index) {
    if (Scheduler_IsSlotLive(index))
        FreeSlot(index);
}

void IDSUpdated::Scheduler_ClearSlots() {
    for (uint index = slots.count; index; )
        Scheduler_FreeSlotIfLive(--index);
    slots.CDSPtrSlotVec_Resize(0);
}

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

void IDSUpdated::Scheduler_EnsureCapacity(uint count) {
    int firstNewSlot = slots.count;
    if (count > slots.count) {
        slots.CDSPtrSlotVec_Resize(count);
        for (; firstNewSlot < static_cast<int>(count); ++firstNewSlot)
            slots.entries[firstNewSlot] = 0;
    }
}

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

IDSUpdated::EventSlot* IDSUpdated::Scheduler_GetEventSlot(uint index) {
    if (Scheduler_IsSlotLive(index))
        return SlotAt(index);
    return 0;
}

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

void IDSUpdated::Scheduler_SetEventLastFireMs(uint index, int timeMs) {
    if (Scheduler_IsSlotLive(index)) {
        if (timeMs == EventSlot::Now)
            timeMs = SchedulerTimeMs();
        Scheduler_GetEventSlot(index)->lastFireMs = timeMs;
    }
}

void IDSUpdated::Scheduler_SetEventDelayMs(uint index, uint delayMs) {
    if (Scheduler_IsSlotLive(index))
        Scheduler_GetEventSlot(index)->delayMs = delayMs;
}

void IDSUpdated::Scheduler_SuspendSlot(uint index) {
    if (Scheduler_IsSlotLive(index)) {
        EventSlot* slot = Scheduler_GetEventSlot(index);
        slot->flags |= EventSlot::Suspended;
        ++slot->suspendDepth;
    }
}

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
