#include "CDSResInfo.h"
#include "IDSStream.h"

// !FUNC 0x0047d170 BEGIN
ClassRegEntry resourceInfoClass(CDSResInfo::ClassId, &objectClass, CDSResInfo::CreateObject);
// !FUNC 0x0047d170 END

// !FUNC 0x0047e9f0 BEGIN
// !FUNC 0x0047e9f0 END

// !FUNC 0x0047d1a0 BEGIN
CDSInterfaceLink resourceInfoStreamable(&resourceInfoClass, &streamableInterface,
    CastClassInterface<CDSResInfo, IDSStreamable>);
// !FUNC 0x0047d1a0 END

// !FUNC 0x0047ea00 BEGIN
// !FUNC 0x0047ea00 END

// !FUNC 0x00409470 BEGIN
CDSClassRegistry* IDSResource::GetInterfaceTypeInfo() {
    return &resourceInterface;
}
// !FUNC 0x00409470 END

// !FUNC 0x00409480 BEGIN
bool IDSResource::DefaultResourceFlag() {
    return false;
}
// !FUNC 0x00409480 END

// !FUNC 0x004339f0 BEGIN
ClassRegEntry* CDSResInfo::GetObjectClassTable() {
    return &resourceInfoClass;
}
// !FUNC 0x004339f0 END

// !FUNC 0x00433a00 BEGIN
// !FUNC 0x00433a00 END

// !FUNC 0x00433a10 BEGIN
CDSResInfo::~CDSResInfo() {
    ReleaseEmbeddedResource();
}
// !FUNC 0x00433a10 END

// !FUNC 0x00433a70 BEGIN
// !FUNC 0x00433a70 END

// !FUNC 0x00434270 BEGIN
void CDSResInfo::ReleaseEmbeddedResource() {
    if (resource)
        static_cast<IDSResource*>(resource->CheckedCast(IDSResource::InterfaceId))->Detach();
}
// !FUNC 0x00434270 END

// !FUNC 0x00434290 BEGIN
void CDSResInfo::Deserialize(IDSStream* stream) {
    stream->ReadBytes(&resourceKey, sizeof(resourceKey));
    stream->ReadBytes(&classId, sizeof(classId));
}
// !FUNC 0x00434290 END

// !FUNC 0x004342c0 BEGIN
void CDSResInfo::Serialize(IDSStream* stream) {
    stream->WriteBytes(&resourceKey, sizeof(resourceKey));
    stream->WriteBytes(&classId, sizeof(classId));
}
// !FUNC 0x004342c0 END

// !FUNC 0x00434900 BEGIN
void* CDSResInfo::CreateObject() {
    return new CDSResInfo;
}
// !FUNC 0x00434900 END
