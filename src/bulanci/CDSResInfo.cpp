#include "CDSResInfo.h"
#include "IDSStream.h"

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
uchar* CDSResInfo::CDSResInfo_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7f28);
}
// !FUNC 0x004339f0 END

// !FUNC 0x00433a00 BEGIN
/* 433A00-433A08 00008 */
uchar CDSResInfo::CDSResInfo_ScalarDeletingDtorThunk(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00433a00 END

// !FUNC 0x00433a10 BEGIN
/* 433A10-433A69 00059 */
uchar CDSResInfo::CDSResInfo_dtor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00433a10 END

// !FUNC 0x00433a70 BEGIN
/* 433A70-433A8E 0001E */
void* CDSResInfo::CDSResInfo_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00433a70 END

// !FUNC 0x00434270 BEGIN
/* 434270-434286 00016 */
void CDSResInfo::CDSResInfo_ReleaseEmbeddedResource(void* param_1) { STUB_BODY(); }
// !FUNC 0x00434270 END

// !FUNC 0x00434290 BEGIN
/* 434290-4342BB 0002B */
void CDSResInfo::Deserialize(IDSStream* stream) {
    stream->ReadBytes(&resourceKey, sizeof(resourceKey));
    stream->ReadBytes(&resourceSize, sizeof(resourceSize));
}
// !FUNC 0x00434290 END

// !FUNC 0x004342c0 BEGIN
/* 4342C0-4342EB 0002B */
void CDSResInfo::Serialize(IDSStream* stream) {
    stream->WriteBytes(&resourceKey, sizeof(resourceKey));
    stream->WriteBytes(&resourceSize, sizeof(resourceSize));
}
// !FUNC 0x004342c0 END


