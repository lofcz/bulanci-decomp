#include "CDSEasyMemStream.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
#include <string.h>
// !PROLOGUE END

// !FUNC 0x00409170 BEGIN
/* 409170-4091EE 0007E */
void* CDSEasyMemStream::CDSEasyMemStream_ctor(int initialCapacity, int growthStep) { STUB_BODY(); return 0; }
// !FUNC 0x00409170 END

// !FUNC 0x004091f0 BEGIN
/* 4091F0-4091F6 00006 */
uchar* CDSEasyMemStream::CDSEasyMemStream_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7d34);
}
// !FUNC 0x004091f0 END

// !FUNC 0x00409200 BEGIN
/* 409200-409214 00014 */
void CDSEasyMemStream::Close() {
    ReleaseBackingBuffer();
    flags = Closed;
}
// !FUNC 0x00409200 END

// !FUNC 0x00409220 BEGIN
/* 409220-409225 00005 */
longlong CDSEasyMemStream::GetSize() {
    return size;
}
// !FUNC 0x00409220 END

// !FUNC 0x00409230 BEGIN
/* 409230-409235 00005 */
longlong CDSEasyMemStream::TellPosition() {
    return position;
}
// !FUNC 0x00409230 END

// !FUNC 0x00430980 BEGIN
/* 430980-4309EB 0006B */
void CDSEasyMemStream::Seek(longlong offset, int mode) { STUB_BODY(); }
// !FUNC 0x00430980 END

// !FUNC 0x004309f0 BEGIN
/* 4309F0-430A3F 0004F */
void CDSEasyMemStream::SetSize(longlong length) { STUB_BODY(); }
// !FUNC 0x004309f0 END

// !FUNC 0x00409240 BEGIN
/* 409240-409248 00008 */
uchar CDSEasyMemStream::CDSEasyMemStream_ScalarDeletingDtor_thunk_Sub4(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00409240 END

// !FUNC 0x00409250 BEGIN
/* 409250-409258 00008 */
uchar CDSEasyMemStream::CDSEasyMemStream_ScalarDeletingDtor_thunk(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00409250 END

// !FUNC 0x00409270 BEGIN
/* 409270-4092E7 00077 */
void CDSEasyMemStream::CDSEasyMemStream_dtor() { STUB_BODY(); }
// !FUNC 0x00409270 END

// !FUNC 0x004092f0 BEGIN
/* 4092F0-40930E 0001E */
void* CDSEasyMemStream::CDSEasyMemStream_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004092f0 END

// !FUNC 0x004306c0 BEGIN
/* 4306C0-4306DE 0001E */
void CDSEasyMemStream::ReleaseBackingBuffer() {
    if (buffer)
        reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_Free(buffer);
    buffer = 0;
}
// !FUNC 0x004306c0 END

// !FUNC 0x004306e0 BEGIN
/* 4306E0-4307ED 0010D */
void CDSEasyMemStream::CDSEasyMemStream_EnsureCapacity(int required) { STUB_BODY(); }
// !FUNC 0x004306e0 END

// !FUNC 0x00430a40 BEGIN
/* 430A40-430A67 00027 */
CDsString CDSEasyMemStream::GetStreamName() {
    return CDsString(L"EasyMemoryStream");
}
// !FUNC 0x00430a40 END

// !FUNC 0x00430d60 BEGIN
/* 430D60-430DAE 0004E */
void CDSEasyMemStream::CDSEasyMemStream_InitBackingBuffer(int initialCapacity, int growthStep) {
    _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
    if (buffer)
        allocator->Runtime_Free(buffer);
    buffer = 0;
    buffer = static_cast<uchar*>(allocator->Runtime_MallocOrThrow(initialCapacity));
    capacity = initialCapacity;
    position = size = 0;
    start = 0;
    growth = growthStep;
    flags = 7;
}
// !FUNC 0x00430d60 END

// !FUNC 0x00430db0 BEGIN
/* 430DB0-430DB8 00008 */
void CDSEasyMemStream::LockRegion(longlong offset, longlong length) {
    RaiseUnsupportedOperation(5);
}
// !FUNC 0x00430db0 END

// !FUNC 0x00430dc0 BEGIN
/* 430DC0-430DC8 00008 */
void CDSEasyMemStream::UnlockRegion(longlong offset, longlong length) {
    RaiseUnsupportedOperation(6);
}
// !FUNC 0x00430dc0 END

