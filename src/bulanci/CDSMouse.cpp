#include "CDSMouse.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
CDSObject* CDSMouse::GetOwner() {
    return this;
}

void CDSMouse::ReleaseObject() {
    ReleaseRef();
}
// !PROLOGUE END

// !FUNC 0x00423b10 BEGIN
/* 423B10-423B16 00006 */
ClassRegEntry* CDSMouse::GetObjectClassTable() {
    return &DAT_004b3b54;
}
// !FUNC 0x00423b10 END

// !FUNC 0x00423b20 BEGIN
/* 423B20-423B28 00008 */
// Compiler-generated deleting destructor for IDSReferenced.
// !FUNC 0x00423b20 END

// !FUNC 0x0042aa30 BEGIN
/* 42AA30-42AA56 00026 */
void* __cdecl CDSMouse::CreateObject() {
    return new CDSMouse;
}
// !FUNC 0x0042aa30 END

// !FUNC 0x0047c600 BEGIN
ClassRegEntry DAT_004b3b54(0x1d, &DAT_004b7bfc, CDSMouse::CreateObject);
// !FUNC 0x0047c600 END

// !FUNC 0x0047e5c0 BEGIN
// Compiler-generated cleanup for DAT_004b3b54.
// !FUNC 0x0047e5c0 END

// !FUNC 0x0047c630 BEGIN
CDSInterfaceLink mouseReferencedLink(&DAT_004b3b54, &DAT_004b7c20,
    CastClassInterface<CDSMouse, IDSReferenced>);
// !FUNC 0x0047c630 END

// !FUNC 0x0047e5d0 BEGIN
// Compiler-generated cleanup for mouseReferencedLink.
// !FUNC 0x0047e5d0 END
