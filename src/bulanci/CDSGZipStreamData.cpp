#include "CDSGZipStreamData.h"
#include "CDSAllocator.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047d420 BEGIN
ClassRegEntry gzipDataClass(0x24, &DAT_004b7bfc, CDSGZipStreamData::CreateObject);
// !FUNC 0x0047d420 END

// !FUNC 0x0047eae0 BEGIN
// !FUNC 0x0047eae0 END

// !FUNC 0x0047d450 BEGIN
CDSInterfaceLink gzipDataReferenced(&gzipDataClass, &DAT_004b7c20,
    CastClassInterface<CDSGZipStreamData, IDSReferenced>);
// !FUNC 0x0047d450 END

// !FUNC 0x0047eaf0 BEGIN
// !FUNC 0x0047eaf0 END

CDSObject* CDSGZipStreamData::GetOwner() {
    return this;
}

void CDSGZipStreamData::ReleaseObject() {
    ReleaseRef();
}

// !FUNC 0x00434fa0 BEGIN
ClassRegEntry* CDSGZipStreamData::GetObjectClassTable() {
    return &gzipDataClass;
}
// !FUNC 0x00434fa0 END

// !FUNC 0x00434fb0 BEGIN
// !FUNC 0x00434fb0 END

// !FUNC 0x00434fc0 BEGIN
CDSGZipStreamData::~CDSGZipStreamData() {
    if (offsets)
        DAT_004b7c94.Free(offsets);
}
// !FUNC 0x00434fc0 END

// !FUNC 0x00435030 BEGIN
// !FUNC 0x00435030 END

// !FUNC 0x00435470 BEGIN
void* CDSGZipStreamData::CreateObject() {
    return new CDSGZipStreamData;
}
// !FUNC 0x00435470 END
