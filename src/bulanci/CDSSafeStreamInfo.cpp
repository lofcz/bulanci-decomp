#include "CDSSafeStreamInfo.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDSSafeStreamInfo::classInfo(ClassId, &CDSChained::classInfo,
    CreateObject);

void* CDSSafeStreamInfo::CreateObject() {
    return new CDSSafeStreamInfo;
}

ClassRegEntry* CDSSafeStreamInfo::GetObjectClassTable() {
    return &classInfo;
}
