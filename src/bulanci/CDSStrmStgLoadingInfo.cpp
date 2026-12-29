#include "CDSStrmStgLoadingInfo.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047d0a0 BEGIN
ClassRegEntry DAT_004b7edc(0x52, &DAT_004b7cb8, CDSStrmStgLoadingInfo::CreateObject);
// !FUNC 0x0047d0a0 END

// !FUNC 0x0047e9a0 BEGIN
// !FUNC 0x0047e9a0 END

// !FUNC 0x00433db0 BEGIN
ClassRegEntry* CDSStrmStgLoadingInfo::GetObjectClassTable() {
    return &DAT_004b7edc;
}
// !FUNC 0x00433db0 END

// !FUNC 0x004340c0 BEGIN
void* CDSStrmStgLoadingInfo::CreateObject() {
    return new CDSStrmStgLoadingInfo;
}
// !FUNC 0x004340c0 END
