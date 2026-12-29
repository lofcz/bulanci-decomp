#ifndef _C_D_S_WORKING_THREAD
#define _C_D_S_WORKING_THREAD

#include <globals.h>
#include "IDSInterface.h"

// Type descriptor 4B0250 appears only in derived class hierarchies.
class __declspec(novtable) IDSRunnable : public IDSInterface {
	HANDLE handle;
	uint threadId;
	CDSException* exception;
	// Q14: ThreadProc stores this at 44714B; the joining thread polls it
	// at 4470C1 until the OS reports that the worker has exited.
	volatile bool finished;
public:
	virtual void Run() = 0;
	// !DECL 0x004470c0 BEGIN
	/* 4470C0 */ bool HasExited();
	// !DECL 0x004470c0 END
	// !DECL 0x004470f0 BEGIN
	/* 4470F0 */ static uint __stdcall ThreadProc(void* arg);
	// !DECL 0x004470f0 END
	// !DECL 0x00447170 BEGIN
	/* 447170 */ IDSRunnable();
	// !DECL 0x00447170 END
	// !DECL 0x00447190 BEGIN
	/* 447190 */ virtual ~IDSRunnable();
	// !DECL 0x00447190 END
	// !DECL 0x004471d0 BEGIN
	/* 4471D0 */ void Start(bool suspended);
	// !DECL 0x004471d0 END
};

class CDSWorkingThread : public CDSObject::VirtualBase, public IDSRunnable {
	void (__cdecl *callback)(void*);
	void* context;
public:
	// !DECL 0x00447210 BEGIN
	/* 447210 */ uchar* CDSWorkingThread_GetClassTable();
	// !DECL 0x00447210 END
	// !DECL 0x00447220 BEGIN
	/* 447220 */ virtual void Run();
	// !DECL 0x00447220 END
	// !DECL 0x00447230 BEGIN
	/* 447230 */ uchar CDSWorkingThread_OnChainEvent(uchar param_1);
	// !DECL 0x00447230 END
	// !DECL 0x00447240 BEGIN
	/* 447240 */ uchar CDSWorkingThread_dtor(uint* param_1);
	// !DECL 0x00447240 END
	// !DECL 0x004472e0 BEGIN
	/* 4472E0 */ void* CDSWorkingThread_DtorScalar(uchar param_1);
	// !DECL 0x004472e0 END
};

#endif
