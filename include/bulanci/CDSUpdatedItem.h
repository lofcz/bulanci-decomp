#pragma once

#include <globals.h>
#include "CDSPtrSlotVec.h"
#include "IDSInterface.h"
#include "CDSCollection.h"

class IDSUpdated;

class CDSUpdatedItem : public CDSObject {
public:
    enum { ClassId = 0x53 };
    IDSUpdated* owner;

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() {}
    static void* CreateObject();

    virtual ClassRegEntry* GetObjectClassTable();
};

class __declspec(novtable) IDSUpdated : public IDSInterface {
public:
    enum { InterfaceId = 5 };

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual void OnTimer(uint index) = 0;
    void BeforeTimerScan();
    uint BeginTimerScan() {
        BeforeTimerScan();
        return slots.count;
    }

    struct EventSlot {
        enum { Suspended = 1, TrackTime = 2, Repeat = 4 };
        enum { Now = -1 };
        static const uint Append = ~0u;
        uint lastFireMs;
        uint delayMs;
        uint flags;
        uint suspendDepth;
        IDSUpdated* owner;
        uint index;
        uint userData;

        bool IsSuspended() const { return (flags & Suspended) != 0; }
    };
private:
    CDSUpdatedItem registration;
    CDSPtrSlotVec slots;
    bool dispatching;

    EventSlot* SlotAt(uint index) const {
        return static_cast<EventSlot*>(slots.entries[index]);
    }
    void FreeSlot(uint index);
public:
    bool Scheduler_IsSlotSuspended(uint index);

    IDSUpdated();
    virtual ~IDSUpdated();

    bool Scheduler_IsSlotLive(uint index);
    void Scheduler_FreeSlotIfLive(uint index);
    void Scheduler_ClearSlots();
    void Scheduler_DispatchDueEvents();
    void Scheduler_EnsureCapacity(uint count);
    static void Scheduler_PulseTasks();
    EventSlot* Scheduler_GetEventSlot(uint index);
    EventSlot* Scheduler_RegisterEventSlot(uint index, uint delayMs, uint flags);
    void Scheduler_SetEventLastFireMs(uint index, int timeMs);
    void Scheduler_SetEventDelayMs(uint index, uint delayMs);
    void Scheduler_SuspendSlot(uint index);
    void Scheduler_ResumeSlot(uint index, int startMs);
};

STATIC_ASSERT(sizeof(CDSUpdatedItem) == 8);
STATIC_ASSERT(sizeof(IDSUpdated::EventSlot) == 0x1c);
STATIC_ASSERT(sizeof(IDSUpdated) == 0x18);
