#include "CDSStrmStgLoadingInfo.h"
#include "CDSClassRegistry.h"

ClassRegEntry streamStorageLoadingInfoClass(CDSStrmStgLoadingInfo::ClassId, &chainedClass,
    CDSStrmStgLoadingInfo::CreateObject);

ClassRegEntry* CDSStrmStgLoadingInfo::GetObjectClassTable() {
    return &streamStorageLoadingInfoClass;
}

void* CDSStrmStgLoadingInfo::CreateObject() {
    return new CDSStrmStgLoadingInfo;
}
