#include "CDSObject.h"
#include "CDSClassRegistry.h"
#include "CDSSimpleException.h"

ClassRegEntry CDSObject::classInfo(ClassId, 0, 0);

ClassRegEntry* CDSObject::GetObjectClassTable() {
    return &classInfo;
}

void CDSObject::ReleaseObject() {
    delete this;
}

IDSInterface* CDSObject::TryCast(uint interfaceId) {
    for (ClassRegEntry* entry = GetObjectClassTable(); entry; entry = entry->base) {
        for (CDSInterfaceLink* link = entry->interfaces; link; link = link->next) {
            if (link->type->id == interfaceId)
                return link->cast(this);
        }
    }
    return 0;
}

IDSInterface* CDSObject::CheckedCast(uint interfaceId) {
    IDSInterface* result = TryCast(interfaceId);
    if (!result)
        CDSSimpleException::Throw(
            CDSSimpleException::NoInterface, GameText::InterfaceNotFound);
    return result;
}

void IDSInterface::AddRef() {
    GetOwnerAs<IDSReferenced>()->AddRef();
}
