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
ClassRegEntry* CDSMouse::GetObjectClassTable() {
    return &mouseClass;
}
// !FUNC 0x00423b10 END

// !FUNC 0x00423b20 BEGIN
// !FUNC 0x00423b20 END

// !FUNC 0x0042aa30 BEGIN
void* __cdecl CDSMouse::CreateObject() {
    return new CDSMouse;
}
// !FUNC 0x0042aa30 END

// !FUNC 0x0047c600 BEGIN
ClassRegEntry mouseClass(CDSMouse::ClassId, &objectClass, CDSMouse::CreateObject);
// !FUNC 0x0047c600 END

// !FUNC 0x0047e5c0 BEGIN
// !FUNC 0x0047e5c0 END

// !FUNC 0x0047c630 BEGIN
CDSInterfaceLink mouseReferencedLink(&mouseClass, &referencedInterface,
    CastClassInterface<CDSMouse, IDSReferenced>);
// !FUNC 0x0047c630 END

// !FUNC 0x0047e5d0 BEGIN
// !FUNC 0x0047e5d0 END
