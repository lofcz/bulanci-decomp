#include "CDSResInfo.h"
#include "IDSStream.h"

ClassRegEntry resourceInfoClass(CDSResInfo::ClassId, &objectClass, CDSResInfo::CreateObject);

CDSInterfaceLink resourceInfoStreamable(&resourceInfoClass, &streamableInterface,
    CastClassInterface<CDSResInfo, IDSStreamable>);

CDSClassRegistry* IDSResource::GetInterfaceTypeInfo() {
    return &resourceInterface;
}

bool IDSResource::DefaultResourceFlag() {
    return false;
}

ClassRegEntry* CDSResInfo::GetObjectClassTable() {
    return &resourceInfoClass;
}

CDSResInfo::~CDSResInfo() {
    ReleaseEmbeddedResource();
}

void CDSResInfo::ReleaseEmbeddedResource() {
    if (resource)
        static_cast<IDSResource*>(resource->CheckedCast(IDSResource::InterfaceId))->Detach();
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
