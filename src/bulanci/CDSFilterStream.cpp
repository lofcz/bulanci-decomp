#include "CDSFilterStream.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
#include "CDSClassRegistry.h"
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
char** CDSFilterStream::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b7cfc);
}
// !FUNC 0x00430080 END

// !FUNC 0x00430090 BEGIN
/* 430090-43009D 0000D */
longlong CDSFilterStream::TellPosition() {
    return position - origin;
}
// !FUNC 0x00430090 END

// !FUNC 0x004300d0 BEGIN
/* 4300D0-4300F0 00020 */
CDsString CDSFilterStream::GetStreamName() {
    return source->GetStreamName();
}
// !FUNC 0x004300d0 END

// !FUNC 0x00430400 BEGIN
/* 430400-43041A 0001A */
void CDSFilterStream::ReleaseInnerStream() {
    source.Clear();
}
// !FUNC 0x00430400 END

// !FUNC 0x00430b90 BEGIN
/* 430B90-430C0A 0007A */
CDSFilterStream::~CDSFilterStream() {
    ReleaseInnerStream();
}
// !FUNC 0x00430b90 END

// !FUNC 0x00430c10 BEGIN
/* 430C10-430C24 00014 */
void CDSFilterStream::Close() {
    ReleaseInnerStream();
    flags = Closed;
}
// !FUNC 0x00430c10 END

// !FUNC 0x00430ca0 BEGIN
/* 430CA0-430CFB 0005B */
void CDSFilterStream::BindSource(IDSStream* stream, longlong start, longlong end) {
    _Globals::CDSObject_AddRef(stream);
    source.Reset(stream);
    origin = start;
    position = start;
    limit = end;
    flags = source->flags;
    source->Seek(origin, 0);
}
// !FUNC 0x00430ca0 END

// !FUNC 0x00430dd0 BEGIN
/* 430DD0-430E64 00094 */
CDSFilterStream::CDSFilterStream(IDSStream* stream, longlong start, longlong end) {
    BindSource(stream, start, end);
}
// !FUNC 0x00430dd0 END

// !FUNC 0x00430f40 BEGIN
/* 430F40-430FFE 000BE */
CDSObject* CDSFilterStream::Clone() {
    IDSClonable* clonable = static_cast<IDSClonable*>(
        static_cast<CDSRegisteredObject*>(source->GetOwner())->CheckedCast(2));
    CDSRegisteredObject* clone = static_cast<CDSRegisteredObject*>(clonable->Clone());
    CDSStreamRef copy(clone, *reinterpret_cast<const CDSClassRegistry*>(&DAT_004b7ce0));
    CDSFilterStream* filter = new CDSFilterStream(copy, origin, limit);
    copy.Detach();
    return reinterpret_cast<CDSObject*>(filter);
}
// !FUNC 0x00430f40 END

