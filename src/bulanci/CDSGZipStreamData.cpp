#include "CDSGZipStreamData.h"
#include "CDSAllocator.h"
#include "CDSClassRegistry.h"

ClassRegEntry gzipDataClass(CDSGZipStreamData::ClassId, &objectClass,
    CDSGZipStreamData::CreateObject);

CDSInterfaceLink gzipDataReferenced(&gzipDataClass, &referencedInterface,
    CastClassInterface<CDSGZipStreamData, IDSReferenced>);

CDSObject* CDSGZipStreamData::GetOwner() {
    return this;
}

void CDSGZipStreamData::ReleaseObject() {
    ReleaseRef();
}

ClassRegEntry* CDSGZipStreamData::GetObjectClassTable() {
    return &gzipDataClass;
}

CDSGZipStreamData::~CDSGZipStreamData() {
    if (offsets)
        dsAllocator.Free(offsets);
}

void* CDSGZipStreamData::CreateObject() {
    return new CDSGZipStreamData;
}
