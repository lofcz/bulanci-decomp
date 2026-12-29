#include "CDSResInfo.h"
#include "IDSStream.h"

ClassRegEntry resourceInfoClass(CDSResInfo::ClassId, &objectClass, CDSResInfo::CreateObject);

CDSInterfaceLink resourceInfoStreamable(&resourceInfoClass, &streamableInterface,
    CastClassInterface<CDSResInfo, IDSStreamable>);

CDSClassRegistry* IDSResource::GetInterfaceTypeInfo() {
    return &resourceInterface;
}

bool IDSResource::RequiresSeparateStream() {
    return false;
}

ClassRegEntry* CDSResInfo::GetObjectClassTable() {
    return &resourceInfoClass;
}

CDSResInfo::~CDSResInfo() {
    DetachResource();
}

void CDSResInfo::DetachResource() {
    if (resource)
        resource->CheckedCast<IDSResource>()->Detach();
}

void CDSResInfo::Deserialize(IDSStream* stream) {
    stream->ReadBytes(&resourceKey, sizeof(resourceKey));
    stream->ReadBytes(&classId, sizeof(classId));
}

void CDSResInfo::Serialize(IDSStream* stream) {
    stream->WriteBytes(&resourceKey, sizeof(resourceKey));
    stream->WriteBytes(&classId, sizeof(classId));
}

void* CDSResInfo::CreateObject() {
    return new CDSResInfo;
}
