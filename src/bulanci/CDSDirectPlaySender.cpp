#include "CDSDirectPlaySender.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
extern "C" __declspec(dllimport) BOOL __stdcall SetEvent(HANDLE event);
// !PROLOGUE END

// !FUNC 0x0043aba0 BEGIN
/* 43ABA0-43ABB1 00011 */
void CDSDirectPlaySender::Bind(DirectPlayConnection* peer, uint player) {
    connection = peer;
    playerId = player;
}
// !FUNC 0x0043aba0 END

// !FUNC 0x0043ad20 BEGIN
/* 43AD20-43AD55 00035 */
void CDSDirectPlaySender::CDSDirectPlaySender_ThreadEntry(uchar param_1) { STUB_BODY(); }
// !FUNC 0x0043ad20 END

// !FUNC 0x0043b120 BEGIN
/* 43B120-43B126 00006 */
uchar* CDSDirectPlaySender::CDSDirectPlaySender_GetTypeID_thunk() {
    return reinterpret_cast<uchar*>(&DAT_004b8588);
}
// !FUNC 0x0043b120 END

// !FUNC 0x0043b130 BEGIN
/* 43B130-43B136 00006 */
uchar* CDSDirectPlaySender::CDSDirectPlaySender_GetTypeID() {
    return reinterpret_cast<uchar*>(&DAT_004b83dc);
}
// !FUNC 0x0043b130 END

// !FUNC 0x0043b140 BEGIN
/* 43B140-43B148 00008 */
uchar CDSDirectPlaySender::CDSDirectPlaySender_scalar_deleting_dtor_thunk(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0043b140 END

// !FUNC 0x0043b150 BEGIN
/* 43B150-43B1FD 000AD */
void CDSDirectPlaySender::CDSDirectPlaySender_dtor_body(uchar param_1) { STUB_BODY(); }
// !FUNC 0x0043b150 END

// !FUNC 0x0043b530 BEGIN
/* 43B530-43B54E 0001E */
void* CDSDirectPlaySender::CDSDirectPlaySender_scalar_deleting_dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0043b530 END

// !FUNC 0x0043abc0 BEGIN
/* 43ABC0-43ABC8 00008 */
void CDSDirectPlaySender::Unbind() {
    connection = 0;
}
// !FUNC 0x0043abc0 END

// !FUNC 0x0043b550 BEGIN
/* 43B550-43B58C 0003C */
void CDSDirectPlaySender::EnsureScratchBuffer(uint length) {
    if (length > scratchCapacity) {
        _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
        if (scratch)
            allocator->Runtime_Free(scratch);
        scratch = 0;
        scratch = allocator->Runtime_MallocOrThrow(length);
        scratchCapacity = length;
    }
}
// !FUNC 0x0043b550 END

// !FUNC 0x0043b680 BEGIN
/* 43B680-43B6CF 0004F */
void CDSDirectPlaySender::EnqueueSend(const void* data, uint length) {
    queue.Lock();
    EnsureScratchBuffer(length);
    queue.Write(&length, sizeof(length));
    queue.Write(data, length);
    queue.Unlock();
    SetEvent(wakeEvent);
}
// !FUNC 0x0043b680 END

