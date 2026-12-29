#ifndef BULANCI_CDSUPDATEDITEM_H
#define BULANCI_CDSUPDATEDITEM_H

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
    // !DECL 0x0042eee0 BEGIN
    static void* CreateObject();
    // !DECL 0x0042eee0 END

    // !DECL 0x0042ea70 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0042ea70 END
};

class __declspec(novtable) IDSUpdated : public IDSInterface {
public:
    enum { InterfaceId = 5 };

    // !DECL 0x004034d0 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x004034d0 END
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
    // !DECL 0x004033b0 BEGIN
    bool Scheduler_IsSlotSuspended(uint index);
    // !DECL 0x004033b0 END

    // !DECL 0x0042f060 BEGIN
    IDSUpdated();
    // !DECL 0x0042f060 END
    // !DECL 0x0042f140 BEGIN
    virtual ~IDSUpdated();
    // !DECL 0x0042f140 END

    // !DECL 0x0042eaa0 BEGIN
    bool Scheduler_IsSlotLive(uint index);
    // !DECL 0x0042eaa0 END
    // !DECL 0x0042eac0 BEGIN
    void Scheduler_FreeSlotIfLive(uint index);
    // !DECL 0x0042eac0 END
    // !DECL 0x0042eb00 BEGIN
    void Scheduler_ClearSlots();
    // !DECL 0x0042eb00 END
    // !DECL 0x0042eb30 BEGIN
    void Scheduler_DispatchDueEvents();
    // !DECL 0x0042eb30 END
    // !DECL 0x0042ebb0 BEGIN
    void Scheduler_EnsureCapacity(uint count);
    // !DECL 0x0042ebb0 END
    // !DECL 0x0042ebf0 BEGIN
    static void Scheduler_PulseTasks();
    // !DECL 0x0042ebf0 END
    // !DECL 0x0042f1e0 BEGIN
    EventSlot* Scheduler_GetEventSlot(uint index);
    // !DECL 0x0042f1e0 END
    // !DECL 0x0042f210 BEGIN
    EventSlot* Scheduler_RegisterEventSlot(uint index, uint delayMs, uint flags);
    // !DECL 0x0042f210 END
    // !DECL 0x0042f290 BEGIN
    void Scheduler_SetEventLastFireMs(uint index, int timeMs);
    // !DECL 0x0042f290 END
    // !DECL 0x0042f2d0 BEGIN
    void Scheduler_SetEventDelayMs(uint index, uint delayMs);
    // !DECL 0x0042f2d0 END
    // !DECL 0x0042f300 BEGIN
    void Scheduler_SuspendSlot(uint index);
    // !DECL 0x0042f300 END
    // !DECL 0x0042f330 BEGIN
    void Scheduler_ResumeSlot(uint index, int startMs);
    // !DECL 0x0042f330 END
};

STATIC_ASSERT(sizeof(CDSUpdatedItem) == 8);
STATIC_ASSERT(sizeof(IDSUpdated::EventSlot) == 0x1c);
STATIC_ASSERT(sizeof(IDSUpdated) == 0x18);

#endif
