#include "CDSResInfo.h"
#include "IDSStream.h"

ClassRegEntry CDSResInfo::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSResInfo::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSResInfo, IDSStreamable>);

CDSClassRegistry* IDSResource::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

bool IDSResource::RequiresSeparateStream() {
    return false;
}

ClassRegEntry* CDSResInfo::GetObjectClassTable() {
    return &classInfo;
}

CDSResInfo::~CDSResInfo() {
    DetachResource();
}

void CDSResInfo::DetachResource() {
    if (resource)
        resource->CheckedCast<IDSResource>()->Detach();
}

void CDSResInfo::Deserialize(IDSStream* stream) {
    stream->ReadBytes(&resourceId, sizeof(resourceId));
    stream->ReadBytes(&classId, sizeof(classId));
}

void CDSResInfo::Serialize(IDSStream* stream) {
    stream->WriteBytes(&resourceId, sizeof(resourceId));
    stream->WriteBytes(&classId, sizeof(classId));
}

void* CDSResInfo::CreateObject() {
    return new CDSResInfo;
}
