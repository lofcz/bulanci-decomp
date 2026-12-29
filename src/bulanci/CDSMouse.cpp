#include "CDSMouse.h"
#include "CDSClassRegistry.h"

CDSObject* CDSMouse::GetOwner() {
    return this;
}

void CDSMouse::ReleaseObject() {
    ReleaseRef();
}

ClassRegEntry* CDSMouse::GetObjectClassTable() {
    return &mouseClass;
}

void* __cdecl CDSMouse::CreateObject() {
    return new CDSMouse;
}

ClassRegEntry mouseClass(CDSMouse::ClassId, &objectClass, CDSMouse::CreateObject);

CDSInterfaceLink mouseReferencedLink(&mouseClass, &referencedInterface,
    CastClassInterface<CDSMouse, IDSReferenced>);
