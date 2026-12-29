#include "CDSGZipStreamData.h"
#include "CDSAllocator.h"
#include "CDSClassRegistry.h"

DS_IMPLEMENT_CLASS(CDSGZipStreamData, CDSObject);
DS_IMPLEMENT_INTERFACE(CDSGZipStreamData, IDSReferenced, referencedLink);

CDSObject* CDSGZipStreamData::GetOwner() {
    return this;
}

void CDSGZipStreamData::ReleaseObject() {
    ReleaseRef();
}

CDSGZipStreamData::~CDSGZipStreamData() {
    if (offsets)
        dsAllocator.Free(offsets);
}
