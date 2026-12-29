#include "CDSSafeStreamInfo.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047dd90 BEGIN
ClassRegEntry safeStreamInfoClass(CDSSafeStreamInfo::ClassId, &chainedClass,
    CDSSafeStreamInfo::CreateObject);
// !FUNC 0x0047dd90 END

// !FUNC 0x0047ee60 BEGIN
// !FUNC 0x0047ee60 END

// !FUNC 0x00447050 BEGIN
void* CDSSafeStreamInfo::CreateObject() {
    return new CDSSafeStreamInfo;
}
// !FUNC 0x00447050 END

// !FUNC 0x00446cb0 BEGIN
ClassRegEntry* CDSSafeStreamInfo::GetObjectClassTable() {
    return &safeStreamInfoClass;
}
// !FUNC 0x00446cb0 END

// !FUNC 0x00446cc0 BEGIN
// !FUNC 0x00446cc0 END

// !FUNC 0x00446cd0 BEGIN
// !FUNC 0x00446cd0 END

// !FUNC 0x00447080 BEGIN
// !FUNC 0x00447080 END
