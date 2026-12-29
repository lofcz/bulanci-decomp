#include "CDSUpdatedItem.h"
#include "CDSClassRegistry.h"
#include "CDSAllocator.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
STATIC_ASSERT(sizeof(IDSUpdated::EventSlot) == 0x1c);
STATIC_ASSERT(sizeof(CDSUpdatedItem) == 8);
STATIC_ASSERT(sizeof(CDSCollection) == 0x18);
STATIC_ASSERT(sizeof(IDSUpdated) == 0x18);

static inline uint SchedulerTimeMs() {
    return DAT_004b3bd8;
}
// !PROLOGUE END

// !FUNC 0x0047c7f0 BEGIN
CDSClassRegistry DAT_004b7c40(5); // IDSUpdated
// !FUNC 0x0047c7f0 END

// !FUNC 0x0047e680 BEGIN
// VC8 generates the exit callback for DAT_004b7c40.
// !FUNC 0x0047e680 END

// !FUNC 0x0047c8d0 BEGIN
ClassRegEntry updatedItemClass(0x53, &DAT_004b7bfc, CDSUpdatedItem::CreateObject);
// !FUNC 0x0047c8d0 END

// !FUNC 0x0047e6e0 BEGIN
// VC8 generates the exit callback for updatedItemClass.
// !FUNC 0x0047e6e0 END

// !FUNC 0x0042eee0 BEGIN
/* 42EEE0-42EEF8 00018 */
void* CDSUpdatedItem::CreateObject() {
    return new CDSUpdatedItem;
}
// !FUNC 0x0042eee0 END

// !FUNC 0x004034d0 BEGIN
/* 4034D0-4034D6 00006 */
uchar* IDSUpdated::GetInterfaceTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7c40);
}
// !FUNC 0x004034d0 END

// 41BAB0 calls the shared empty hook at 467430 on its IDSUpdated base
// immediately before reading the number of registered timer slots.
void IDSUpdated::BeforeTimerScan() {}

// !FUNC 0x004033b0 BEGIN
/* 4033B0-4033CB 0001B */
bool IDSUpdated::Scheduler_IsSlotSuspended(uint index) {
    return (Scheduler_GetEventSlot(index)->flags & EventSlot::Suspended) == EventSlot::Suspended;
}
// !FUNC 0x004033b0 END

// !FUNC 0x0042ea70 BEGIN
/* 42EA70-42EA76 00006 */
char** CDSUpdatedItem::GetObjectClassTable() {
    return reinterpret_cast<char**>(&updatedItemClass);
}
// !FUNC 0x0042ea70 END

// !FUNC 0x0042f060 BEGIN
/* 42F060-42F13C 000DC */
IDSUpdated::IDSUpdated() {
    if (!DAT_004b7be8)
        DAT_004b7be8 = new CDSCollection;
    registration.owner = this;
    int i = DAT_004b7be8->count;
    while (i--) {
        if (!DAT_004b7be8->items[i])
            break;
    }
    if (i == -1)
        DAT_004b7be8->CDSCollection_InsertKeyed(&registration, 0, true);
    else
        DAT_004b7be8->items[i] = &registration;
    ++DAT_004b7bec;
    dispatching = false;
}
// !FUNC 0x0042f060 END

// !FUNC 0x0042f140 BEGIN
/* 42F140-42F1DE 0009E */
IDSUpdated::~IDSUpdated() {
    Scheduler_ClearSlots();
    int i = DAT_004b7be8->CDSCollection_FindKeyIndex(&registration, 0);
    DAT_004b7be8->items[i] = 0;
    if (--DAT_004b7bec == 0) {
        DAT_004b7be8->ReleaseObject();
        DAT_004b7be8 = 0;
    }
}
// !FUNC 0x0042f140 END

// !FUNC 0x0042eaa0 BEGIN
/* 42EAA0-42EABE 0001E */
bool IDSUpdated::Scheduler_IsSlotLive(uint index) {
    if (index >= slots.count)
        return false;
    return slots.entries[index] != 0;
}
// !FUNC 0x0042eaa0 END

// !FUNC 0x0042eac0 BEGIN
/* 42EAC0-42EAF2 00032 */
void IDSUpdated::Scheduler_FreeSlotIfLive(uint index) {
    if (Scheduler_IsSlotLive(index)) {
        DAT_004b7c94.Free(slots.entries[index]);
        slots.entries[index] = 0;
    }
}
// !FUNC 0x0042eac0 END

// !FUNC 0x0042eb00 BEGIN
/* 42EB00-42EB2C 0002C */
void IDSUpdated::Scheduler_ClearSlots() {
    for (uint i = slots.count; i != 0; )
        Scheduler_FreeSlotIfLive(--i);
    slots.CDSPtrSlotVec_Resize(0);
}
// !FUNC 0x0042eb00 END

// !FUNC 0x0042eb30 BEGIN
/* 42EB30-42EBA1 00071 */
void IDSUpdated::Scheduler_DispatchDueEvents() {
    for (uint i = slots.count; i != 0; ) {
        EventSlot* slot = static_cast<EventSlot*>(slots.entries[--i]);
        if (!slot)
            continue;
        while (!(slot->flags & EventSlot::Suspended) &&
               slot->lastFireMs + slot->delayMs <= SchedulerTimeMs()) {
            slot->lastFireMs += slot->delayMs;
            OnTimer(i);
            if (!(slot->flags & EventSlot::Repeat)) {
                DAT_004b7c94.Free(slots.entries[i]);
                slots.entries[i] = 0;
                break;
            }
        }
    }
}
// !FUNC 0x0042eb30 END

// !FUNC 0x0042ebb0 BEGIN
/* 42EBB0-42EBE6 00036 */
void IDSUpdated::Scheduler_EnsureCapacity(uint count) {
    int i = slots.count;
    if (count > static_cast<uint>(i)) {
        slots.CDSPtrSlotVec_Resize(count);
        for (; i < static_cast<int>(count); ++i)
            slots.entries[i] = 0;
    }
}
// !FUNC 0x0042ebb0 END

// !FUNC 0x0042ebf0 BEGIN
/* 42EBF0-42EC35 00045 */
void IDSUpdated::Scheduler_PulseTasks() {
    if (!DAT_004b7be8)
        return;
    for (uint i = DAT_004b7be8->count; i != 0; ) {
        --i;
        if (!DAT_004b7be8)
            break;
        CDSUpdatedItem* item = static_cast<CDSUpdatedItem*>(DAT_004b7be8->items[i]);
        if (item) {
            item->owner->dispatching = true;
            item->owner->Scheduler_DispatchDueEvents();
            item->owner->dispatching = false;
        }
    }
}
// !FUNC 0x0042ebf0 END

// !FUNC 0x0042f1e0 BEGIN
/* 42F1E0-42F204 00024 */
IDSUpdated::EventSlot* IDSUpdated::Scheduler_GetEventSlot(uint index) {
    if (Scheduler_IsSlotLive(index))
        return static_cast<EventSlot*>(slots.entries[index]);
    return 0;
}
// !FUNC 0x0042f1e0 END

// !FUNC 0x0042f210 BEGIN
/* 42F210-42F285 00075 */
IDSUpdated::EventSlot* IDSUpdated::Scheduler_RegisterEventSlot(uint index, uint delayMs, uint flags) {
    if (index == ~0u)
        index = slots.count;
    Scheduler_EnsureCapacity(index + 1);
    Scheduler_FreeSlotIfLive(index);
    void*& entry = slots.entries[index];
    EventSlot* slot = static_cast<EventSlot*>(
        DAT_004b7c94.Allocate(sizeof(EventSlot)));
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
/* 42F290-42F2C1 00031 */
void IDSUpdated::Scheduler_SetEventLastFireMs(uint index, int timeMs) {
    if (Scheduler_IsSlotLive(index)) {
        if (timeMs == -1)
            timeMs = SchedulerTimeMs();
        Scheduler_GetEventSlot(index)->lastFireMs = timeMs;
    }
}
// !FUNC 0x0042f290 END

// !FUNC 0x0042f2d0 BEGIN
/* 42F2D0-42F2F6 00026 */
void IDSUpdated::Scheduler_SetEventDelayMs(uint index, uint delayMs) {
    if (Scheduler_IsSlotLive(index))
        Scheduler_GetEventSlot(index)->delayMs = delayMs;
}
// !FUNC 0x0042f2d0 END

// !FUNC 0x0042f300 BEGIN
/* 42F300-42F32A 0002A */
void IDSUpdated::Scheduler_SuspendSlot(uint index) {
    if (Scheduler_IsSlotLive(index)) {
        EventSlot* slot = Scheduler_GetEventSlot(index);
        slot->flags |= EventSlot::Suspended;
        ++slot->suspendDepth;
    }
}
// !FUNC 0x0042f300 END

// !FUNC 0x0042f330 BEGIN
/* 42F330-42F388 00058 */
void IDSUpdated::Scheduler_ResumeSlot(uint index, int startMs) {
    if (!Scheduler_IsSlotLive(index))
        return;
    EventSlot* slot = Scheduler_GetEventSlot(index);
    if ((slot->flags & EventSlot::Suspended) && --slot->suspendDepth == 0) {
        slot->flags &= ~EventSlot::Suspended;
        if (slot->flags & EventSlot::TrackTime) {
            if (startMs == -1)
                slot->lastFireMs = SchedulerTimeMs();
            else
                slot->lastFireMs += SchedulerTimeMs() - startMs;
        }
    }
}
// !FUNC 0x0042f330 END

