#include "CDSChained.h"

// !PROLOGUE BEGIN
STATIC_ASSERT(sizeof(CDSChained) == 0x10);
extern "C" const void* const CDSChained_secondary_vftable[];
// !PROLOGUE END

// !FUNC 0x004032c0 BEGIN
/* 4032C0-4032C6 00006 */
uchar* CDSChained::CDSChained_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7cb8);
}
// !FUNC 0x004032c0 END

// !FUNC 0x004032d0 BEGIN
/* 4032D0-40338A 000BA */
uint* CDSChained::CDSChained_ctor(uint* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004032d0 END

// !FUNC 0x0040b560 BEGIN
/* 40B560-40B637 000D7 */
void* CDSChained::CDSChained_InitWithRect(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040b560 END

// !FUNC 0x0042f8a0 BEGIN
/* 42F8A0-42F8AE 0000E */
void CDSChained::ResetBaseVtables() {
    streamableVtable = CDSChained_secondary_vftable;
    objectVtable = &CDSObject_vftable;
}
// !FUNC 0x0042f8a0 END

// !FUNC 0x00433dc0 BEGIN
/* 433DC0-433DC8 00008 */
uchar CDSChained::CDSChained_ScalarDeletingDtor_thunk(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00433dc0 END

// !FUNC 0x00433dd0 BEGIN
/* 433DD0-433DEE 0001E */
void* CDSChained::CDSChained_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00433dd0 END

