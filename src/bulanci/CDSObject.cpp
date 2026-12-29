#include "CDSObject.h"

// !FUNC 0x004011e0 BEGIN
/* 4011E0-4011E6 00006 */
char** CDSObject::CDSObject_GetClassTable() {
    return reinterpret_cast<char**>(&DAT_004b7bfc);
}
// !FUNC 0x004011e0 END

// !FUNC 0x00403510 BEGIN
/* 403510-403517 00007 */
void CDSObject::CDSObject_AssignIDSReferencedVftable() {
    *reinterpret_cast<const void* const**>(this) = CDSObject_vftable;
}
// !FUNC 0x00403510 END

// !FUNC 0x00414a80 BEGIN
/* 414A80-414C51 001D1 */
CGame* CDSObject::CGame_ctor(CGame* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00414a80 END


// !FUNC 0x004245c0 BEGIN
/* 4245C0-4245CE 0000E */
uchar CDSObject::CDSObject_ReleaseViaVtable(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004245c0 END

// !FUNC 0x00425620 BEGIN
/* 425620-4256B5 00095 */
void* CDSObject::CDSObject_CtorWithImage(int* param_1, int param_2, char param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00425620 END

// !FUNC 0x004256c0 BEGIN
/* 4256C0-42572E 0006E */
void CDSObject::CDSObject_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x004256c0 END

// !FUNC 0x0042eb00 BEGIN
/* 42EB00-42EB2C 0002C */
uchar CDSObject::CDSUpdatedItem_ReleaseSchedulerAndAudioBank(CBulanek* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042eb00 END

// !FUNC 0x0042f140 BEGIN
/* 42F140-42F1DE 0009E */
void CDSObject::CDSUpdatedItem_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x0042f140 END



// !FUNC 0x0043b060 BEGIN
/* 43B060-43B117 000B7 */
uchar CDSObject::CDSDirectPlaySender_ctor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0043b060 END

// !FUNC 0x0043c7c0 BEGIN
/* 43C7C0-43C89D 000DD */
uint* CDSObject::CDSDirectSound_ctor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0043c7c0 END

// !FUNC 0x00447170 BEGIN
/* 447170-447181 00011 */
void* CDSObject::CDSWorkingThread_InitState() {
    // Both derived constructors supply the thread subobject and install its vtable.
    struct ThreadState {
        const void* vtable;
        HANDLE handle;
        uint threadId;
        uint field0c;
        bool started;
    };
    ThreadState* thread = reinterpret_cast<ThreadState*>(this);
    thread->handle = 0;
    thread->threadId = 0;
    thread->field0c = 0;
    thread->started = false;
    return thread;
}
// !FUNC 0x00447170 END

// !FUNC 0x004471d0 BEGIN
/* 4471D0-44720E 0003E */
uchar CDSObject::CDSWorkingThread_Start(char param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004471d0 END

