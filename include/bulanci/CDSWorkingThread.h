#pragma once

#include "IDSInterface.h"

class CDSException;

class __declspec(novtable) IDSRunnable : public IDSInterface {
    HANDLE handle;
    uint threadId;
    CDSException* workerException;
    volatile bool finished;

public:
    DS_DECLARE_INTERFACE(12);

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual void Run() = 0;
    bool HasExited();
    static uint __stdcall ThreadProc(void* context);
    IDSRunnable();
    virtual ~IDSRunnable();
    void Start(bool suspended);
};

C_ASSERT(sizeof(IDSRunnable) == 0x14);

class CDSWorkingThread : public CDSObject, public IDSRunnable {
    static CDSInterfaceLink runnableLink;

    typedef void (__cdecl *Callback)(void*);

    Callback callback;
    void* context;

public:
    DS_DECLARE_CLASS(0x12);

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void Run();
};

C_ASSERT(sizeof(CDSWorkingThread) == 0x20);
