#include "CDSStrmStgLoadingInfo.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDSStrmStgLoadingInfo::classInfo(ClassId, &CDSChained::classInfo,
    CreateObject);

ClassRegEntry* CDSStrmStgLoadingInfo::GetObjectClassTable() {
    return &classInfo;
}

void* CDSStrmStgLoadingInfo::CreateObject() {
    return new CDSStrmStgLoadingInfo;
}
