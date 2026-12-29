#include "CDSWav.h"

// !PROLOGUE BEGIN
STATIC_ASSERT(sizeof(IDSAudioSource) == 0x14);
// !PROLOGUE END

// !FUNC 0x0041a510 BEGIN
/* 41A510-41A516 00006 */
uchar* CDSWav::CDSWav_GetClassMeta() {
    return reinterpret_cast<uchar*>(&DAT_004b83c0);
}
// !FUNC 0x0041a510 END

// !FUNC 0x0041a520 BEGIN
/* 41A520-41A526 00006 */
uchar* CDSWav::CDSWav_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b8410);
}
// !FUNC 0x0041a520 END

// !FUNC 0x0041a530 BEGIN
/* 41A530-41A538 00008 */
uchar CDSWav::CDSWav_ScalarDeletingDtor_thunk(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041a530 END

// !FUNC 0x0041a540 BEGIN
/* 41A540-41A548 00008 */
uchar CDSWav::CDSWav_ScalarDeletingDtor_thunk_Sub4(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041a540 END

// !FUNC 0x0041bbe0 BEGIN
/* 41BBE0-41BBFE 0001E */
void* CDSWav::CDSWav_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041bbe0 END

// !FUNC 0x00433040 BEGIN
/* 433040-433069 00029 */
void CDSWav::CDSWav_ReleaseRefcount() {
    ReleaseRef();
}
// !FUNC 0x00433040 END

// !FUNC 0x00433070 BEGIN
/* 433070-433078 00008 */
uchar CDSWav::CDSMpxStream_ReleaseRefcount_thunk_Sub18(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00433070 END

// !FUNC 0x004330a0 BEGIN
/* 4330A0-4330A8 00008 */
uchar CDSWav::CDSMpxStream_ReleaseRefcount_thunk_Sub4(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004330a0 END

// !FUNC 0x0043b950 BEGIN
/* 43B950-43B953 00003 */
uint CDSWav::CDSWav_HandleAcquireReadThunk() {
    return 0;
}
// !FUNC 0x0043b950 END



