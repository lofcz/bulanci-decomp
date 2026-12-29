#ifndef _C_D_S_UPDATED_ITEM
#define _C_D_S_UPDATED_ITEM

#include <globals.h>
#include "CDSPtrSlotVec.h"
#include "IDSInterface.h"
#include "CDSCollection.h"

class IDSUpdated;

// The scheduler registry stores a CDSUpdatedItem for each IDSUpdated interface.
class CDSUpdatedItem : public CDSObject {
public:
    virtual CDSObject* GetOwner() { return this; }
	// !DECL 0x0042eee0 BEGIN
	/* 42EEE0 */ static void* CreateObject();
	// !DECL 0x0042eee0 END
	IDSUpdated* owner;
	virtual void ReleaseObject() {}

	// !DECL 0x0042ea70 BEGIN
	/* 42EA70 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0042ea70 END
};

// Type descriptor 4AE440 appears only in derived class hierarchies.
class __declspec(novtable) IDSUpdated : public IDSInterface {
public:
	// !DECL 0x004034d0 BEGIN
	/* 4034D0 */ virtual CDSClassRegistry* GetInterfaceTypeInfo();
	// !DECL 0x004034d0 END
	virtual void OnTimer(uint index) = 0;
	void BeforeTimerScan();
	uint BeginTimerScan() {
		BeforeTimerScan();
		return slots.count;
	}

	struct EventSlot {
		enum { Suspended = 1, TrackTime = 2, Repeat = 4 };
		uint lastFireMs;
		uint delayMs;
		uint flags;
		uint suspendDepth;
		IDSUpdated* owner;
		uint index;
		uint userData;
	};

private:
	CDSUpdatedItem registration;
	CDSPtrSlotVec slots;
	bool dispatching;

public:
	// !DECL 0x004033b0 BEGIN
	/* 4033B0 */ bool Scheduler_IsSlotSuspended(uint index);
	// !DECL 0x004033b0 END

	// !DECL 0x0042f060 BEGIN
	/* 42F060 */ IDSUpdated();
	// !DECL 0x0042f060 END
	// !DECL 0x0042f140 BEGIN
	/* 42F140 */ virtual ~IDSUpdated();
	// !DECL 0x0042f140 END

	// !DECL 0x0042eaa0 BEGIN
	/* 42EAA0 */ bool Scheduler_IsSlotLive(uint index);
	// !DECL 0x0042eaa0 END
	// !DECL 0x0042eac0 BEGIN
	/* 42EAC0 */ void Scheduler_FreeSlotIfLive(uint index);
	// !DECL 0x0042eac0 END
	// !DECL 0x0042eb00 BEGIN
	/* 42EB00 */ void Scheduler_ClearSlots();
	// !DECL 0x0042eb00 END
	// !DECL 0x0042eb30 BEGIN
	/* 42EB30 */ void Scheduler_DispatchDueEvents();
	// !DECL 0x0042eb30 END
	// !DECL 0x0042ebb0 BEGIN
	/* 42EBB0 */ void Scheduler_EnsureCapacity(uint count);
	// !DECL 0x0042ebb0 END
	// !DECL 0x0042ebf0 BEGIN
	/* 42EBF0 */ static void Scheduler_PulseTasks();
	// !DECL 0x0042ebf0 END
	// !DECL 0x0042f1e0 BEGIN
	/* 42F1E0 */ EventSlot* Scheduler_GetEventSlot(uint index);
	// !DECL 0x0042f1e0 END
	// !DECL 0x0042f210 BEGIN
	/* 42F210 */ EventSlot* Scheduler_RegisterEventSlot(uint index, uint delayMs, uint flags);
	// !DECL 0x0042f210 END
	// !DECL 0x0042f290 BEGIN
	/* 42F290 */ void Scheduler_SetEventLastFireMs(uint index, int timeMs);
	// !DECL 0x0042f290 END
	// !DECL 0x0042f2d0 BEGIN
	/* 42F2D0 */ void Scheduler_SetEventDelayMs(uint index, uint delayMs);
	// !DECL 0x0042f2d0 END
	// !DECL 0x0042f300 BEGIN
	/* 42F300 */ void Scheduler_SuspendSlot(uint index);
	// !DECL 0x0042f300 END
	// !DECL 0x0042f330 BEGIN
	/* 42F330 */ void Scheduler_ResumeSlot(uint index, int startMs);
	// !DECL 0x0042f330 END
};

#endif
