#include "CDSChained.h"
#include "CDSClassRegistry.h"

ClassRegEntry chainedClass(CDSChained::ClassId, &objectClass, CDSChained::CreateObject);

CDSInterfaceLink chainedStreamable(&chainedClass, &streamableInterface,
    CastClassInterface<CDSChained, IDSStreamable>);

void* CDSChained::CreateObject() {
    return new CDSChained;
}

ClassRegEntry* CDSChained::GetObjectClassTable() {
    return &chainedClass;
}

CDSChained::~CDSChained() {}
