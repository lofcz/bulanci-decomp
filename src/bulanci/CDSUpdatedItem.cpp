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

bool IDSUpdated::IsSlotSuspended(uint index) {
    return (GetEventSlot(index)->flags & EventSlot::Suspended) == EventSlot::Suspended;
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
        if (!(*updatedItems)[vacancy])
            break;
    }
    if (vacancy == CDSCollection::NotFound)
        updatedItems->InsertKeyed(&registration, 0, true);
    else
        (*updatedItems)[vacancy] = &registration;
    ++updateClientCount;
    dispatching = false;
}

IDSUpdated::~IDSUpdated() {
    ClearSlots();
    int index = updatedItems->FindKey(&registration, 0);
    (*updatedItems)[index] = 0;
    if (--updateClientCount == 0) {
        updatedItems->ReleaseObject();
        updatedItems = 0;
    }
}

bool IDSUpdated::IsSlotLive(uint index) {
    if (index >= slots.count)
        return false;
    return slots[index] != 0;
}

inline void IDSUpdated::FreeSlot(uint index) {
    dsAllocator.Free(slots[index]);
    slots[index] = 0;
}

void IDSUpdated::FreeSlotIfLive(uint index) {
    if (IsSlotLive(index))
        FreeSlot(index);
}

void IDSUpdated::ClearSlots() {
    for (uint index = slots.count; index; )
        FreeSlotIfLive(--index);
    slots.Resize(0);
}

void IDSUpdated::DispatchDueEvents() {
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

void IDSUpdated::EnsureSlotCapacity(uint count) {
    int firstNewSlot = slots.count;
    if (count > slots.count) {
        slots.Resize(count);
        for (; firstNewSlot < static_cast<int>(count); ++firstNewSlot)
            slots[firstNewSlot] = 0;
    }
}

void IDSUpdated::UpdateTimers() {
    if (!updatedItems)
        return;
    for (uint i = updatedItems->count; i != 0; ) {
        --i;
        if (!updatedItems)
            break;
        CDSUpdatedItem* item = updatedItems->Get<CDSUpdatedItem>(i);
        if (item) {
            item->owner->dispatching = true;
            item->owner->DispatchDueEvents();
            item->owner->dispatching = false;
        }
    }
}

IDSUpdated::EventSlot* IDSUpdated::GetEventSlot(uint index) {
    if (IsSlotLive(index))
        return SlotAt(index);
    return 0;
}

IDSUpdated::EventSlot* IDSUpdated::RegisterEventSlot(uint index, uint delayMs, uint flags) {
    if (index == EventSlot::Append)
        index = slots.count;
    EnsureSlotCapacity(index + 1);
    FreeSlotIfLive(index);
    void*& entry = slots[index];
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

void IDSUpdated::SetEventLastFireMs(uint index, int timeMs) {
    if (IsSlotLive(index)) {
        if (timeMs == EventSlot::Now)
            timeMs = SchedulerTimeMs();
        GetEventSlot(index)->lastFireMs = timeMs;
    }
}

void IDSUpdated::SetEventDelayMs(uint index, uint delayMs) {
    if (IsSlotLive(index))
        GetEventSlot(index)->delayMs = delayMs;
}

void IDSUpdated::SuspendSlot(uint index) {
    if (IsSlotLive(index)) {
        EventSlot* slot = GetEventSlot(index);
        slot->flags |= EventSlot::Suspended;
        ++slot->suspendDepth;
    }
}

void IDSUpdated::ResumeSlot(uint index, int startMs) {
    if (!IsSlotLive(index))
        return;
    EventSlot* slot = GetEventSlot(index);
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
