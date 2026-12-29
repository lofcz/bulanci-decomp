#include "CItemInfo.h"
#include "CDSClassRegistry.h"

ClassRegEntry CItemInfo::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

ClassRegEntry* CItemInfo::GetObjectClassTable() {
    return &classInfo;
}

CDSObject* CItemInfo::GetOwner() {
    return this;
}

void* CItemInfo::CreateObject() {
    return new CItemInfo;
}
