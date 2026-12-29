#include "CDSGZipStreamData.h"
#include "CDSAllocator.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDSGZipStreamData::classInfo(ClassId, &CDSObject::classInfo,
    CreateObject);

CDSInterfaceLink gzipDataReferenced(&CDSGZipStreamData::classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSGZipStreamData, IDSReferenced>);

CDSObject* CDSGZipStreamData::GetOwner() {
    return this;
}

void CDSGZipStreamData::ReleaseObject() {
    ReleaseRef();
}

ClassRegEntry* CDSGZipStreamData::GetObjectClassTable() {
    return &classInfo;
}

CDSGZipStreamData::~CDSGZipStreamData() {
    if (offsets)
        dsAllocator.Free(offsets);
}

void* CDSGZipStreamData::CreateObject() {
    return new CDSGZipStreamData;
}
