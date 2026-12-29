#include "CDSSafeStream.h"

// !PROLOGUE BEGIN
STATIC_ASSERT(sizeof(CDSSafeStream) == 0x48);
extern "C" {
    __declspec(dllimport) void __stdcall EnterCriticalSection(CRITICAL_SECTION* section);
    __declspec(dllimport) void __stdcall LeaveCriticalSection(CRITICAL_SECTION* section);
}

class StreamLock {
    CRITICAL_SECTION* section;
public:
    explicit StreamLock(CRITICAL_SECTION* lock) : section(lock) {
        EnterCriticalSection(section);
    }
    ~StreamLock() {
        LeaveCriticalSection(section);
    }
};
// !PROLOGUE END

// !FUNC 0x00433ab0 BEGIN
/* 433AB0-433B53 000A3 */
void* CDSSafeStream::CDSSafeStream_ctor(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00433ab0 END

// !FUNC 0x00433b60 BEGIN
/* 433B60-433B66 00006 */
uchar* CDSSafeStream::CDSSafeStream_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b853c);
}
// !FUNC 0x00433b60 END

// !FUNC 0x00433b70 BEGIN
/* 433B70-433B84 00014 */
void CDSSafeStream::Close() {
    ClearThreadSlices();
    flags = Closed;
}
// !FUNC 0x00433b70 END

// !FUNC 0x00433b90 BEGIN
/* 433B90-433B98 00008 */
uchar CDSSafeStream::CDSSafeStream_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00433b90 END

// !FUNC 0x00433ba0 BEGIN
/* 433BA0-433BA8 00008 */
uchar CDSSafeStream::CDSSafeStream_ScalarDeletingDtor_thunk_Sub0c(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00433ba0 END

// !FUNC 0x00433bb0 BEGIN
/* 433BB0-433BB8 00008 */
uchar CDSSafeStream::CDSSafeStream_ScalarDeletingDtor_thunk_Sub14(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00433bb0 END

// !FUNC 0x00433bc0 BEGIN
/* 433BC0-433C52 00092 */
void CDSSafeStream::CDSSafeStream_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00433bc0 END

// !FUNC 0x00433c90 BEGIN
/* 433C90-433CAE 0001E */
void* CDSSafeStream::CDSSafeStream_ScalarDeletingDtor_00433c90(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00433c90 END

// !FUNC 0x00433d70 BEGIN
/* 433D70-433D78 00008 */
uchar CDSSafeStream::CDSSafeStream_ReleaseViaChained(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00433d70 END

// !FUNC 0x00446c00 BEGIN
/* 446C00-446C0A 0000A */
void CDSSafeStream::WriteBytes(const void*, uint) {
    RaiseUnsupportedOperation(2);
}
// !FUNC 0x00446c00 END

// !FUNC 0x00446c10 BEGIN
/* 446C10-446C18 00008 */
void CDSSafeStream::Flush() {
    RaiseUnsupportedOperation(7);
}
// !FUNC 0x00446c10 END

// !FUNC 0x00446c20 BEGIN
/* 446C20-446C2A 0000A */
void CDSSafeStream::SetSize(longlong) {
    RaiseUnsupportedOperation(4);
}
// !FUNC 0x00446c20 END

// !FUNC 0x00446c30 BEGIN
/* 446C30-446C96 00066 */
void CDSSafeStream::ClearThreadSlices() {
    StreamLock lock(&criticalSection);
    threadSlices.ClearChildren(true);
    name.Clear();
}
// !FUNC 0x00446c30 END

// !FUNC 0x00446ca0 BEGIN
/* 446CA0-446CA8 00008 */
CDSObject* CDSSafeStream::Clone() {
    ++refCount;
    return reinterpret_cast<CDSObject*>(this);
}
// !FUNC 0x00446ca0 END

// !FUNC 0x00446d30 BEGIN
/* 446D30-446D88 00058 */
uint* CDSSafeStream::CDSSafeStream_InitBase(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00446d30 END

// !FUNC 0x00446d90 BEGIN
/* 446D90-446E9E 0010E */
IDSStream* CDSSafeStream::GetThreadSlice() { STUB_BODY(); return 0; }
// !FUNC 0x00446d90 END

// !FUNC 0x00446f90 BEGIN
/* 446F90-446FA1 00011 */
void CDSSafeStream::ReadBytes(void* buffer, uint size) {
    GetThreadSlice()->ReadBytes(buffer, size);
}
// !FUNC 0x00446f90 END

// !FUNC 0x00446fb0 BEGIN
/* 446FB0-446FD3 00023 */
void CDSSafeStream::Seek(longlong offset, int origin) {
    GetThreadSlice()->Seek(offset, origin);
}
// !FUNC 0x00446fb0 END

// !FUNC 0x00446fe0 BEGIN
/* 446FE0-446FF1 00011 */
longlong CDSSafeStream::TellPosition() {
    return GetThreadSlice()->TellPosition();
}
// !FUNC 0x00446fe0 END

// !FUNC 0x00447000 BEGIN
/* 447000-447011 00011 */
longlong CDSSafeStream::GetSize() {
    return GetThreadSlice()->GetSize();
}
// !FUNC 0x00447000 END

// !FUNC 0x00447020 BEGIN
/* 447020-447046 00026 */
CDsString CDSSafeStream::GetStreamName() {
    return name;
}
// !FUNC 0x00447020 END

