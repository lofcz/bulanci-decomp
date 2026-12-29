#include "CDSWorkingThread.h"
#include "CDSClassRegistry.h"
#include "CDSApiException.h"
#include "CDSException.h"
#include <process.h>
#include <errno.h>
#include <stdlib.h>

extern "C" __declspec(dllimport) BOOL __stdcall GetExitCodeThread(HANDLE thread, DWORD* exitCode);
extern "C" __declspec(dllimport) BOOL __stdcall CloseHandle(HANDLE handle);

CDSClassRegistry runnableInterface(IDSRunnable::InterfaceId);

ClassRegEntry workingThreadClass(CDSWorkingThread::ClassId, &objectClass,
    CDSWorkingThread::CreateObject);

CDSInterfaceLink workingThreadRunnable(&workingThreadClass, &runnableInterface,
    CastClassInterface<CDSWorkingThread, IDSRunnable>);

CDSClassRegistry* IDSRunnable::GetInterfaceTypeInfo() {
    return &runnableInterface;
}

bool IDSRunnable::HasExited() {
    if (!finished)
        return false;
    DWORD exitCode;
    GetExitCodeThread(handle, &exitCode);
    return exitCode != STILL_ACTIVE;
}

uint __stdcall IDSRunnable::ThreadProc(void* context) {
    IDSRunnable* runnable = static_cast<IDSRunnable*>(context);
    uint exitCode = EXIT_SUCCESS;
    try {
        runnable->Run();
    } catch (CDSException* error) {
        runnable->workerException = error;
        exitCode = EXIT_FAILURE;
    }
    runnable->finished = true;
    _endthreadex(exitCode);
    return 0;
}

IDSRunnable::IDSRunnable()
    : handle(NULL), threadId(0), workerException(0), finished(false) {}

IDSRunnable::~IDSRunnable() {
    if (handle) {
        while (!HasExited()) {}
        CloseHandle(handle);
    }
    if (workerException)
        workerException->ReleaseObject();
}

void IDSRunnable::Start(bool suspended) {
    uint flags = suspended ? CREATE_SUSPENDED : 0;
    handle = reinterpret_cast<HANDLE>(_beginthreadex(NULL, 0, ThreadProc, this, flags, &threadId));
    if (!handle)
        CDSApiException::CDSApiException_ThrowFromWin32(errno);
}

ClassRegEntry* CDSWorkingThread::GetObjectClassTable() {
    return &workingThreadClass;
}

void CDSWorkingThread::Run() {
    if (callback)
        callback(context);
}

void* CDSWorkingThread::CreateObject() {
    return new CDSWorkingThread;
}
