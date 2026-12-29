#include "CDSMouse.h"
#include "CDSClassRegistry.h"

CDSObject* CDSMouse::GetOwner() {
    return this;
}

void CDSMouse::ReleaseObject() {
    ReleaseRef();
}

DS_IMPLEMENT_CLASS(CDSMouse, CDSObject);
DS_IMPLEMENT_INTERFACE(CDSMouse, IDSReferenced, referencedLink);
