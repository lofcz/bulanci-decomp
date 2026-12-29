#include "CDSObject.h"
#include "CDSClassRegistry.h"

ClassRegEntry objectClass(0x1, 0, 0);

ClassRegEntry* CDSObject::GetObjectClassTable() {
    return &objectClass;
}

void CDSObject::ReleaseObject() {
    delete this;
}

void IDSInterface::AddRef() {
    static_cast<IDSReferenced*>(GetOwner()->CheckedCast(1))->AddRef();
}
