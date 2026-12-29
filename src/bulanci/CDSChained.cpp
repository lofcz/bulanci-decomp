#include "CDSChained.h"

// !PROLOGUE BEGIN
STATIC_ASSERT(sizeof(CDSChained) == 0x10);
// !PROLOGUE END

// !FUNC 0x004032c0 BEGIN
/* 4032C0-4032C6 00006 */
char** CDSChained::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b7cb8);
}
// !FUNC 0x004032c0 END

// !FUNC 0x0042f8a0 BEGIN
/* 42F8A0-42F8AE 0000E */
CDSChained::~CDSChained() {}
// !FUNC 0x0042f8a0 END

// !FUNC 0x00433dc0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00433dc0 END

// !FUNC 0x00433dd0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00433dd0 END

