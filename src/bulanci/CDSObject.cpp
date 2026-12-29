#include "CDSObject.h"
#include "CDSClassRegistry.h"

ClassRegEntry objectClass(CDSObject::ClassId, 0, 0);

ClassRegEntry* CDSObject::GetObjectClassTable() {
    return &objectClass;
}

void CDSObject::ReleaseObject() {
    delete this;
}

void IDSInterface::AddRef() {
    GetOwnerAs<IDSReferenced>()->AddRef();
}
