#include "CDSWorkingThread.h"
#include "CDSClassRegistry.h"
#include "CDSApiException.h"
#include "CDSException.h"
#include <process.h>
#include <errno.h>
#include <stdlib.h>

CDSClassRegistry IDSRunnable::interfaceInfo(InterfaceId);

DS_IMPLEMENT_CLASS(CDSWorkingThread, CDSObject);
DS_IMPLEMENT_INTERFACE(CDSWorkingThread, IDSRunnable, runnableLink);

CDSClassRegistry* IDSRunnable::GetInterfaceTypeInfo() {
    return &interfaceInfo;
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

IDSRunnable::IDSRunnable() : handle(NULL), threadId(0), workerException(0), finished(false) {}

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
        CDSApiException::ThrowFromWin32(errno);
}

void CDSWorkingThread::Run() {
    if (callback)
        callback(context);
}
