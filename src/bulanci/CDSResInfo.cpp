#include "CDSResInfo.h"
#include "IDSStream.h"


// !FUNC 0x00409470 BEGIN
/* 409470-409476 00006 */
uchar* IDSResource::GetInterfaceTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7f04);
}
// !FUNC 0x00409470 END

// !FUNC 0x00409480 BEGIN
/* 409480-409483 00003 */
bool IDSResource::DefaultResourceFlag() {
    return false;
}
// !FUNC 0x00409480 END

// !FUNC 0x00434250 BEGIN
/* 434250-434263 00013 */
void IDSResource::Detach() {
    CDSResInfo* linked = info;
    if (linked) {
        linked->resource = 0;
        linked->owner = 0;
        info = 0;
    }
}
// !FUNC 0x00434250 END

// !FUNC 0x004339f0 BEGIN
/* 4339F0-4339F6 00006 */
char** CDSResInfo::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b7f28);
}
// !FUNC 0x004339f0 END

// !FUNC 0x00433a00 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00433a00 END

// !FUNC 0x00433a10 BEGIN
/* 433A10-433A69 00059 */
CDSResInfo::~CDSResInfo() {
    ReleaseEmbeddedResource();
}
// !FUNC 0x00433a10 END

// !FUNC 0x00433a70 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00433a70 END

// !FUNC 0x00434270 BEGIN
/* 434270-434286 00016 */
void CDSResInfo::ReleaseEmbeddedResource() {
    if (resource)
        static_cast<IDSResource*>(resource->CheckedCast(9))->Detach();
}
// !FUNC 0x00434270 END

// !FUNC 0x00434290 BEGIN
/* 434290-4342BB 0002B */
void CDSResInfo::Deserialize(IDSStream* stream) {
    stream->ReadBytes(&resourceKey, sizeof(resourceKey));
    stream->ReadBytes(&classId, sizeof(classId));
}
// !FUNC 0x00434290 END

// !FUNC 0x004342c0 BEGIN
/* 4342C0-4342EB 0002B */
void CDSResInfo::Serialize(IDSStream* stream) {
    stream->WriteBytes(&resourceKey, sizeof(resourceKey));
    stream->WriteBytes(&classId, sizeof(classId));
}
// !FUNC 0x004342c0 END


