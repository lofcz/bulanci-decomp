#include "CDSResourceSign.h"
#include "IDSStream.h"

// !FUNC 0x00434310 BEGIN
void CDSResourceSign::Serialize(IDSStream* stream) {
    date.Write(stream);
    author.Write(stream);
    description.Write(stream);
    stream->WriteBytes(&flags, sizeof(flags));
}
// !FUNC 0x00434310 END

// !FUNC 0x004343a0 BEGIN
void CDSResourceSign::Deserialize(IDSStream* stream) {
    date.Read(stream);
    author.Read(stream);
    description.Read(stream);
    CDate flagsIntroduced;
    flagsIntroduced.SetDate(2002, 3, 13);
    if (date.Packed() >= flagsIntroduced.Packed())
        stream->ReadBytes(&flags, sizeof(flags));
}
// !FUNC 0x004343a0 END

// !FUNC 0x00434540 BEGIN
/* 434540-4345BE 0007E */
CDSResourceSign::CDSResourceSign() {}
// !FUNC 0x00434540 END

// !FUNC 0x004345c0 BEGIN
/* 4345C0-4345C6 00006 */
char** CDSResourceSign::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b7f48);
}
// !FUNC 0x004345c0 END

// !FUNC 0x004345d0 BEGIN
// !FUNC 0x004345d0 END

// !FUNC 0x004345e0 BEGIN
// !FUNC 0x004345e0 END

// !FUNC 0x004345f0 BEGIN
// !FUNC 0x004345f0 END

// !FUNC 0x00434610 BEGIN
/* 434610-434639 00029 */
void CDSResourceSign::ReleaseObject() {
    IDSReferenced::ReleaseRef();
}
// !FUNC 0x00434610 END

// !FUNC 0x00434640 BEGIN
// !FUNC 0x00434640 END

// !FUNC 0x00434650 BEGIN
// !FUNC 0x00434650 END

// !FUNC 0x00434660 BEGIN
// !FUNC 0x00434660 END

// !FUNC 0x00434670 BEGIN
// !FUNC 0x00434670 END

// !FUNC 0x004349a0 BEGIN
// !FUNC 0x004349a0 END

// !FUNC 0x0047d1d0 BEGIN
/* 47D1D0-47D1F2 00022 */
uchar CDSResourceSign::RegisterCDSResourceSignAsClass94() { STUB_BODY(); return 0; }
// !FUNC 0x0047d1d0 END

// !FUNC 0x0047d200 BEGIN
/* 47D200-47D225 00025 */
uchar CDSResourceSign::RegisterCDSResourceSignAuxClass1() { STUB_BODY(); return 0; }
// !FUNC 0x0047d200 END

// !FUNC 0x0047d230 BEGIN
/* 47D230-47D255 00025 */
uchar CDSResourceSign::RegisterCDSResourceSignAuxClass2() { STUB_BODY(); return 0; }
// !FUNC 0x0047d230 END

// !FUNC 0x0047d260 BEGIN
/* 47D260-47D285 00025 */
uchar CDSResourceSign::RegisterCDSResourceSignAuxClass3() { STUB_BODY(); return 0; }
// !FUNC 0x0047d260 END

// !FUNC 0x00434930 BEGIN
void* CDSResourceSign::CreateObject() {
    return new CDSResourceSign;
}
// !FUNC 0x00434930 END

