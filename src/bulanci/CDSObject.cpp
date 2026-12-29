#include "CDSObject.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDSObject::classInfo(ClassId, 0, 0);

ClassRegEntry* CDSObject::GetObjectClassTable() {
    return &classInfo;
}

void CDSObject::ReleaseObject() {
    delete this;
}

void IDSInterface::AddRef() {
    GetOwnerAs<IDSReferenced>()->AddRef();
}
