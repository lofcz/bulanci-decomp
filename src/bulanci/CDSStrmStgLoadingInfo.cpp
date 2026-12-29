#include "CDSStrmStgLoadingInfo.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047d0a0 BEGIN
ClassRegEntry streamStorageLoadingInfoClass(CDSStrmStgLoadingInfo::ClassId, &chainedClass,
    CDSStrmStgLoadingInfo::CreateObject);
// !FUNC 0x0047d0a0 END

// !FUNC 0x0047e9a0 BEGIN
// !FUNC 0x0047e9a0 END

// !FUNC 0x00433db0 BEGIN
ClassRegEntry* CDSStrmStgLoadingInfo::GetObjectClassTable() {
    return &streamStorageLoadingInfoClass;
}
// !FUNC 0x00433db0 END

// !FUNC 0x004340c0 BEGIN
void* CDSStrmStgLoadingInfo::CreateObject() {
    return new CDSStrmStgLoadingInfo;
}
// !FUNC 0x004340c0 END
