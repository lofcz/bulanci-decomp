#include "CDSStrmResInfo.h"
#include "IDSStream.h"

// !FUNC 0x0047d0d0 BEGIN
ClassRegEntry streamResourceInfoClass(CDSStrmResInfo::ClassId, &resourceInfoClass,
    CDSStrmResInfo::CreateObject);
// !FUNC 0x0047d0d0 END

// !FUNC 0x0047e9b0 BEGIN
// !FUNC 0x0047e9b0 END

// !FUNC 0x00433940 BEGIN
void CDSStrmResInfo::Deserialize(IDSStream* stream) {
    CDSResInfo::Deserialize(stream);
    stream->ReadBytes(&streamOffset, sizeof(streamOffset));
    stream->ReadBytes(&storedSize, sizeof(storedSize));
}
// !FUNC 0x00433940 END

// !FUNC 0x00433980 BEGIN
void CDSStrmResInfo::Serialize(IDSStream* stream) {
    CDSResInfo::Serialize(stream);
    stream->WriteBytes(&streamOffset, sizeof(streamOffset));
    stream->WriteBytes(&storedSize, sizeof(storedSize));
}
// !FUNC 0x00433980 END

// !FUNC 0x00433a90 BEGIN
ClassRegEntry* CDSStrmResInfo::GetObjectClassTable() {
    return &streamResourceInfoClass;
}
// !FUNC 0x00433a90 END

// !FUNC 0x00433d80 BEGIN
void* CDSStrmResInfo::CreateObject() {
    return new CDSStrmResInfo;
}
// !FUNC 0x00433d80 END
