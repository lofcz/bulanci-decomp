#include "CDSMouse.h"

// !FUNC 0x00423b10 BEGIN
/* 423B10-423B16 00006 */
char** CDSMouse::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3b54);
}
// !FUNC 0x00423b10 END

// !FUNC 0x00423b20 BEGIN
/* 423B20-423B28 00008 */
uchar CDSMouse::CDSMouse_ScalarDeletingDtor_thunk(uchar) { STUB_BODY(); return 0; }
// !FUNC 0x00423b20 END

