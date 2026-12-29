#include "CDSMouse.h"
#include "CDSClassRegistry.h"

CDSObject* CDSMouse::GetOwner() {
    return this;
}

void CDSMouse::ReleaseObject() {
    ReleaseRef();
}

ClassRegEntry* CDSMouse::GetObjectClassTable() {
    return &classInfo;
}

void* __cdecl CDSMouse::CreateObject() {
    return new CDSMouse;
}

ClassRegEntry CDSMouse::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink mouseReferencedLink(&CDSMouse::classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSMouse, IDSReferenced>);
