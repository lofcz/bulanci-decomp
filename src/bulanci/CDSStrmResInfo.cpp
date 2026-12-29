#include "CDSStrmResInfo.h"
#include "IDSStream.h"

// !FUNC 0x00433940 BEGIN
/* 433940-433971 00031 */
void CDSStrmResInfo::Deserialize(IDSStream* stream) {
    CDSResInfo::Deserialize(stream);
    stream->ReadBytes(&streamOffset, sizeof(streamOffset));
    stream->ReadBytes(&storedSize, sizeof(storedSize));
}
// !FUNC 0x00433940 END

// !FUNC 0x00433980 BEGIN
/* 433980-4339B1 00031 */
void CDSStrmResInfo::Serialize(IDSStream* stream) {
    CDSResInfo::Serialize(stream);
    stream->WriteBytes(&streamOffset, sizeof(streamOffset));
    stream->WriteBytes(&storedSize, sizeof(storedSize));
}
// !FUNC 0x00433980 END

// !FUNC 0x00433a90 BEGIN
/* 433A90-433A96 00006 */
uchar* CDSStrmResInfo::CDSStrmResInfo_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7ef0);
}
// !FUNC 0x00433a90 END

