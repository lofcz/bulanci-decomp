#ifndef BULANCI_CDS_WORKING_THREAD_H
#define BULANCI_CDS_WORKING_THREAD_H

#include "IDSInterface.h"

class __declspec(novtable) IDSRunnable : public IDSInterface {
    HANDLE handle;
    uint threadId;
    CDSException* workerException;
    volatile bool finished;

public:
    enum { InterfaceId = 12 };

    // !DECL 0x0043b120 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x0043b120 END
    virtual void Run() = 0;
    // !DECL 0x004470c0 BEGIN
    bool HasExited();
    // !DECL 0x004470c0 END
    // !DECL 0x004470f0 BEGIN
    static uint __stdcall ThreadProc(void* context);
    // !DECL 0x004470f0 END
    // !DECL 0x00447170 BEGIN
    IDSRunnable();
    // !DECL 0x00447170 END
    // !DECL 0x00447190 BEGIN
    virtual ~IDSRunnable();
    // !DECL 0x00447190 END
    // !DECL 0x004471d0 BEGIN
    void Start(bool suspended);
    // !DECL 0x004471d0 END
};

STATIC_ASSERT(sizeof(IDSRunnable) == 0x14);

class CDSWorkingThread : public CDSObject, public IDSRunnable {
    typedef void (__cdecl *Callback)(void*);

    Callback callback;
    void* context;

public:
    enum { ClassId = 0x12 };

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    // !DECL 0x00447210 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00447210 END
    // !DECL 0x00447220 BEGIN
    virtual void Run();
    // !DECL 0x00447220 END
    // !DECL 0x00447230 BEGIN
    // !DECL 0x00447230 END
    // !DECL 0x00447240 BEGIN
    // !DECL 0x00447240 END
    // !DECL 0x004472a0 BEGIN
    static void* CreateObject();
    // !DECL 0x004472a0 END
    // !DECL 0x004472e0 BEGIN
    // !DECL 0x004472e0 END
};

STATIC_ASSERT(sizeof(CDSWorkingThread) == 0x20);

#endif
