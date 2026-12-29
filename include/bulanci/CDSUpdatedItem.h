#pragma once

#include <globals.h>
#include "CDSPtrSlotVec.h"
#include "IDSInterface.h"
#include "CDSCollection.h"

class IDSUpdated;

class CDSUpdatedItem : public CDSObject {
public:
    enum { ClassId = 0x53 };
    static ClassRegEntry classInfo;
    IDSUpdated* owner;

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() {}
    static void* CreateObject();

    virtual ClassRegEntry* GetObjectClassTable();
};

class __declspec(novtable) IDSUpdated : public IDSInterface {
public:
    enum { InterfaceId = 5 };
    static CDSClassRegistry interfaceInfo;

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual void OnTimer(uint index) = 0;
    void BeforeTimerScan();
    uint BeginTimerScan() {
        BeforeTimerScan();
        return slots.count;
    }

    struct EventSlot {
        enum Flags {
            Suspended = 1, TrackTime = 2, Repeat = 4,
            Periodic = TrackTime | Repeat,
            PausedPeriodic = Suspended | Periodic
        };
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

        void Suspend() {
            flags |= Suspended;
            ++suspendDepth;
        }
    };
private:
    static CDSCollection* updatedItems;
    static uint updateClientCount;

    CDSUpdatedItem registration;
    CDSPtrSlotVec slots;
    bool dispatching;

    EventSlot* SlotAt(uint index) const {
        return slots.Get<EventSlot>(index);
    }
    void FreeSlot(uint index);
public:
    bool IsSlotSuspended(uint index);

    IDSUpdated();
    virtual ~IDSUpdated();

    bool IsSlotLive(uint index);
    void FreeSlotIfLive(uint index);
    void ClearSlots();
    void DispatchDueEvents();
    void EnsureSlotCapacity(uint count);
    static void UpdateTimers();
    EventSlot* GetEventSlot(uint index);
    EventSlot* RegisterEventSlot(uint index, uint delayMs, uint flags);
    void SetEventLastFireMs(uint index, int timeMs);
    void SetEventDelayMs(uint index, uint delayMs);
    void SuspendSlot(uint index);
    void ResumeSlot(uint index, int pausedAtMs);
};

STATIC_ASSERT(sizeof(CDSUpdatedItem) == 8);
STATIC_ASSERT(sizeof(IDSUpdated::EventSlot) == 0x1c);
STATIC_ASSERT(sizeof(IDSUpdated) == 0x18);
