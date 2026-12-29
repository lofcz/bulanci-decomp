#include "CDSSafeStreamInfo.h"
#include "CDSClassRegistry.h"

ClassRegEntry safeStreamInfoClass(CDSSafeStreamInfo::ClassId, &chainedClass,
    CDSSafeStreamInfo::CreateObject);

void* CDSSafeStreamInfo::CreateObject() {
    return new CDSSafeStreamInfo;
}

ClassRegEntry* CDSSafeStreamInfo::GetObjectClassTable() {
    return &safeStreamInfoClass;
}
