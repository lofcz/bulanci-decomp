#include "CDSWorkingThread.h"

// !PROLOGUE BEGIN
#include "CDSApiException.h"
#include "CDSException.h"
#include <process.h>
#include <errno.h>
extern "C" __declspec(dllimport) BOOL __stdcall GetExitCodeThread(HANDLE thread, DWORD* exitCode);
extern "C" __declspec(dllimport) BOOL __stdcall CloseHandle(HANDLE handle);
STATIC_ASSERT(sizeof(IDSRunnable) == 0x14);
STATIC_ASSERT(sizeof(CDSWorkingThread) == 0x20);
// !PROLOGUE END

// !FUNC 0x004470c0 BEGIN
/* 4470C0-4470E6 00026 */
bool IDSRunnable::HasExited() {
    if (!finished)
        return false;
    DWORD exitCode;
    GetExitCodeThread(handle, &exitCode);
    return exitCode != 259; // STILL_ACTIVE
}
// !FUNC 0x004470c0 END

// !FUNC 0x004470f0 BEGIN
/* 4470F0-44716D 0007D */
uint __stdcall IDSRunnable::ThreadProc(void* arg) {
    IDSRunnable* runnable = static_cast<IDSRunnable*>(arg);
    uint exitCode = 0;
    try {
        runnable->Run();
    } catch (CDSException* error) {
        runnable->exception = error;
        exitCode = 1;
    }
    runnable->finished = true;
    _endthreadex(exitCode);
    return 0;
}
// !FUNC 0x004470f0 END

// !FUNC 0x00447170 BEGIN
/* 447170-447181 00011 */
IDSRunnable* IDSRunnable::InitState() {
    handle = 0;
    threadId = 0;
    exception = 0;
    finished = false;
    return this;
}
// !FUNC 0x00447170 END

// !FUNC 0x00447190 BEGIN
/* 447190-4471C8 00038 */
void IDSRunnable::JoinAndRelease() {
    if (handle) {
        while (!HasExited()) {}
        CloseHandle(handle);
    }
    if (exception)
        exception->objectVtable->release(exception);
}
// !FUNC 0x00447190 END

// !FUNC 0x004471d0 BEGIN
/* 4471D0-44720E 0003E */
void IDSRunnable::Start(bool suspended) {
    enum { CreateSuspended = 4 };
    handle = reinterpret_cast<HANDLE>(_beginthreadex(0, 0, ThreadProc, this,
                                                    suspended ? CreateSuspended : 0, &threadId));
    if (!handle)
        CDSApiException::CDSApiException_ThrowFromWin32(errno);
}
// !FUNC 0x004471d0 END

// !FUNC 0x00447210 BEGIN
/* 447210-447216 00006 */
uchar* CDSWorkingThread::CDSWorkingThread_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b8590);
}
// !FUNC 0x00447210 END

// !FUNC 0x00447220 BEGIN
/* 447220-44722F 0000F */
void CDSWorkingThread::Run() {
    if (callback)
        callback(context);
}
// !FUNC 0x00447220 END

// !FUNC 0x00447230 BEGIN
/* 447230-447238 00008 */
uchar CDSWorkingThread::CDSWorkingThread_OnChainEvent(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00447230 END

// !FUNC 0x00447240 BEGIN
/* 447240-447291 00051 */
uchar CDSWorkingThread::CDSWorkingThread_dtor(uint* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00447240 END

// !FUNC 0x004472e0 BEGIN
/* 4472E0-4472FE 0001E */
void* CDSWorkingThread::CDSWorkingThread_DtorScalar(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004472e0 END

