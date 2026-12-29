#include "CDSWorkingThread.h"
#include "CDSClassRegistry.h"

// !PROLOGUE BEGIN
#include "CDSApiException.h"
#include "CDSException.h"
#include <process.h>
#include <errno.h>
#include <stdlib.h>

extern "C" __declspec(dllimport) BOOL __stdcall GetExitCodeThread(HANDLE thread, DWORD* exitCode);
extern "C" __declspec(dllimport) BOOL __stdcall CloseHandle(HANDLE handle);
// !PROLOGUE END

// !FUNC 0x0047ddc0 BEGIN
CDSClassRegistry runnableInterface(IDSRunnable::InterfaceId);
// !FUNC 0x0047ddc0 END

// !FUNC 0x0047ee70 BEGIN
// !FUNC 0x0047ee70 END

// !FUNC 0x0047dde0 BEGIN
ClassRegEntry workingThreadClass(CDSWorkingThread::ClassId, &objectClass,
    CDSWorkingThread::CreateObject);
// !FUNC 0x0047dde0 END

// !FUNC 0x0047ee80 BEGIN
// !FUNC 0x0047ee80 END

// !FUNC 0x0047de10 BEGIN
CDSInterfaceLink workingThreadRunnable(&workingThreadClass, &runnableInterface,
    CastClassInterface<CDSWorkingThread, IDSRunnable>);
// !FUNC 0x0047de10 END

// !FUNC 0x0047ee90 BEGIN
// !FUNC 0x0047ee90 END

// !FUNC 0x0043b120 BEGIN
CDSClassRegistry* IDSRunnable::GetInterfaceTypeInfo() {
    return &runnableInterface;
}
// !FUNC 0x0043b120 END

// !FUNC 0x004470c0 BEGIN
bool IDSRunnable::HasExited() {
    if (!finished)
        return false;
    DWORD exitCode;
    GetExitCodeThread(handle, &exitCode);
    return exitCode != STILL_ACTIVE;
}
// !FUNC 0x004470c0 END

// !FUNC 0x004470f0 BEGIN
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
// !FUNC 0x004470f0 END

// !FUNC 0x00447170 BEGIN
IDSRunnable::IDSRunnable()
    : handle(NULL), threadId(0), workerException(0), finished(false) {}
// !FUNC 0x00447170 END

// !FUNC 0x00447190 BEGIN
IDSRunnable::~IDSRunnable() {
    if (handle) {
        while (!HasExited()) {}
        CloseHandle(handle);
    }
    if (workerException)
        workerException->ReleaseObject();
}
// !FUNC 0x00447190 END

// !FUNC 0x004471d0 BEGIN
void IDSRunnable::Start(bool suspended) {
    uint flags = suspended ? CREATE_SUSPENDED : 0;
    handle = reinterpret_cast<HANDLE>(_beginthreadex(NULL, 0, ThreadProc, this, flags, &threadId));
    if (!handle)
        CDSApiException::CDSApiException_ThrowFromWin32(errno);
}
// !FUNC 0x004471d0 END

// !FUNC 0x00447210 BEGIN
ClassRegEntry* CDSWorkingThread::GetObjectClassTable() {
    return &workingThreadClass;
}
// !FUNC 0x00447210 END

// !FUNC 0x00447220 BEGIN
void CDSWorkingThread::Run() {
    if (callback)
        callback(context);
}
// !FUNC 0x00447220 END

// !FUNC 0x00447230 BEGIN
// !FUNC 0x00447230 END

// !FUNC 0x00447240 BEGIN
// !FUNC 0x00447240 END

// !FUNC 0x004472a0 BEGIN
void* CDSWorkingThread::CreateObject() {
    return new CDSWorkingThread;
}
// !FUNC 0x004472a0 END

// !FUNC 0x004472e0 BEGIN
// !FUNC 0x004472e0 END
