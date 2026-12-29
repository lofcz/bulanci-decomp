#include "CDSFilterStream.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
// !PROLOGUE END

// !FUNC 0x0042ff90 BEGIN
/* 42FF90-42FF9A 0000A */
void CDSFilterStream::Flush() {
    source->Flush();
}
// !FUNC 0x0042ff90 END

// !FUNC 0x0042ffa0 BEGIN
/* 42FFA0-42FFD5 00035 */
longlong CDSFilterStream::GetSize() {
    longlong size = source->GetSize();
    if (limit >= 0 && size > limit)
        size = limit;
    return size - origin;
}
// !FUNC 0x0042ffa0 END

// !FUNC 0x00430080 BEGIN
/* 430080-430086 00006 */
uchar* CDSFilterStream::CDSFilterStream_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7cfc);
}
// !FUNC 0x00430080 END

// !FUNC 0x00430090 BEGIN
/* 430090-43009D 0000D */
longlong CDSFilterStream::TellPosition() {
    return position - origin;
}
// !FUNC 0x00430090 END

// !FUNC 0x004300a0 BEGIN
/* 4300A0-4300A8 00008 */
uchar CDSFilterStream::CDSFilterStream_ScalarDeletingDtor_thunk_Sub14(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004300a0 END

// !FUNC 0x004300b0 BEGIN
/* 4300B0-4300B8 00008 */
uchar CDSFilterStream::CDSFilterStream_ScalarDeletingDtor_thunk(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004300b0 END

// !FUNC 0x004300c0 BEGIN
/* 4300C0-4300C8 00008 */
uchar CDSFilterStream::CDSFilterStream_ScalarDeletingDtor_thunk_004300c0(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004300c0 END

// !FUNC 0x004300d0 BEGIN
/* 4300D0-4300F0 00020 */
CDsString CDSFilterStream::GetStreamName() {
    return source->GetStreamName();
}
// !FUNC 0x004300d0 END

// !FUNC 0x00430400 BEGIN
/* 430400-43041A 0001A */
__declspec(noinline) void CDSFilterStream::CDSFilterStream_ReleaseInnerStream() {
    if (source)
        source->Release();
    source = 0;
}
// !FUNC 0x00430400 END

// !FUNC 0x00430420 BEGIN
/* 430420-430485 00065 */
void CDSFilterStream::ReadBytes(void* buffer, uint size) {
    if (size) {
        if (limit >= 0 && position + size > limit)
            _Globals::ThrowStreamErrorNoReturn(1, static_cast<IDSStream*>(this), 38);
        source->ReadBytes(buffer, size);
        position += size;
    }
}
// !FUNC 0x00430420 END

// !FUNC 0x00430490 BEGIN
/* 430490-4304F5 00065 */
void CDSFilterStream::WriteBytes(const void* buffer, uint size) {
    if (size) {
        if (limit >= 0 && position + size > limit)
            _Globals::ThrowStreamErrorNoReturn(2, static_cast<IDSStream*>(this), 38);
        source->WriteBytes(buffer, size);
        position += size;
    }
}
// !FUNC 0x00430490 END

// !FUNC 0x00430500 BEGIN
/* 430500-4305BE 000BE */
void CDSFilterStream::Seek(longlong offset, int mode) { STUB_BODY(); }
// !FUNC 0x00430500 END

// !FUNC 0x004305c0 BEGIN
/* 4305C0-430631 00071 */
void CDSFilterStream::LockRegion(longlong offset, longlong size) {
    if (offset < origin || (limit >= 0 && offset + size > limit))
        _Globals::ThrowStreamErrorNoReturn(5, static_cast<IDSStream*>(this), 167);
    source->LockRegion(offset, size);
}
// !FUNC 0x004305c0 END

// !FUNC 0x00430640 BEGIN
/* 430640-4306B1 00071 */
void CDSFilterStream::UnlockRegion(longlong offset, longlong size) {
    if (offset < origin || (limit >= 0 && offset + size > limit))
        _Globals::ThrowStreamErrorNoReturn(6, static_cast<IDSStream*>(this), 158);
    source->UnlockRegion(offset, size);
}
// !FUNC 0x00430640 END

// !FUNC 0x00430b90 BEGIN
/* 430B90-430C0A 0007A */
uchar CDSFilterStream::CDSFilterStream_dtor(uint* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00430b90 END

// !FUNC 0x00430c10 BEGIN
/* 430C10-430C24 00014 */
void CDSFilterStream::Close() {
    CDSFilterStream_ReleaseInnerStream();
    flags = Closed;
}
// !FUNC 0x00430c10 END

// !FUNC 0x00430c30 BEGIN
/* 430C30-430C4E 0001E */
void* CDSFilterStream::CDSFilterStream_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00430c30 END

// !FUNC 0x00430ca0 BEGIN
/* 430CA0-430CFB 0005B */
void CDSFilterStream::CDSFilterStream_BindSource(IDSStream* stream, longlong start, longlong end) { STUB_BODY(); }
// !FUNC 0x00430ca0 END

// !FUNC 0x00430d00 BEGIN
/* 430D00-430D53 00053 */
void CDSFilterStream::SetSize(longlong size) {
    if (limit >= 0)
        RaiseUnsupportedOperation(4);
    if (size == -1)
        size = position - origin;
    source->SetSize(origin + size);
}
// !FUNC 0x00430d00 END

// !FUNC 0x00430dd0 BEGIN
/* 430DD0-430E64 00094 */
void* CDSFilterStream::CDSFilterStream_Ctor(int* param_1, uint param_2, uint param_3, uint param_4, uint param_5) { STUB_BODY(); return 0; }
// !FUNC 0x00430dd0 END

// !FUNC 0x00430f40 BEGIN
/* 430F40-430FFE 000BE */
void* CDSFilterStream::CDSFilterStream_ChainedNewInstance(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00430f40 END

