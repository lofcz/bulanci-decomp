#include "CDSMouse.h"

// !PROLOGUE BEGIN
CDSObject* CDSMouse::GetOwner() {
    return reinterpret_cast<CDSObject*>(this);
}

void CDSMouse::ReleaseObject() {
    ReleaseRef();
}
// !PROLOGUE END

// !FUNC 0x00423b10 BEGIN
/* 423B10-423B16 00006 */
char** CDSMouse::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3b54);
}
// !FUNC 0x00423b10 END

// !FUNC 0x00423b20 BEGIN
/* 423B20-423B28 00008 */
// Compiler-generated deleting destructor for IDSReferenced.
// !FUNC 0x00423b20 END

// !FUNC 0x0042aa30 BEGIN
/* 42AA30-42AA56 00026 */
CDSMouse* CDSMouse::CreateObject() {
    return new CDSMouse;
}
// !FUNC 0x0042aa30 END

