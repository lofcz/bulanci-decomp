#include "CDSChained.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDSChained::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSChained::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSChained, IDSStreamable>);

void* CDSChained::CreateObject() {
    return new CDSChained;
}

ClassRegEntry* CDSChained::GetObjectClassTable() {
    return &classInfo;
}

CDSChained::~CDSChained() {}
