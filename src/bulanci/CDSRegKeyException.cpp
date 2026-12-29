#include "CDSRegKeyException.h"

// !FUNC 0x00437b20 BEGIN
/* 437B20-437B26 00006 */
uchar* CDSRegKeyException::CDSRegKeyException_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b82c8);
}
// !FUNC 0x00437b20 END

// !FUNC 0x00437b30 BEGIN
/* 437B30-437B9A 0006A */
CDSRegKeyException::~CDSRegKeyException() {}
// !FUNC 0x00437b30 END

// !FUNC 0x00437ba0 BEGIN
/* 437BA0-437C34 00094 */
CDSRegKeyException::CDSRegKeyException(uint error, CDsString path)
    : CDSException(classVtable, 8, 10, 1) {
    key = path;
    status = error;
}
// !FUNC 0x00437ba0 END

// !FUNC 0x00437c40 BEGIN
/* 437C40-437CCA 0008A */
wchar_t* CDSRegKeyException::CDSRegKeyException_What(const wchar_t* format) {
    formatted.Format(format, key, CDsString::FromWin32Error(status));
    return formatted.Data() ? formatted.Data() : *reinterpret_cast<wchar_t**>(&PTR_DAT_004b00c8);
}
// !FUNC 0x00437c40 END

// !FUNC 0x004380c0 BEGIN
/* 4380C0-43813B 0007B */
void* __cdecl CDSRegKeyException::CreateObject() {
    return new CDSRegKeyException;
}
// !FUNC 0x004380c0 END

// !FUNC 0x00438140 BEGIN
/* 438140-43815E 0001E */
// Q14: Explicit scalar deleting destructor.
void* CDSRegKeyException::CDSRegKeyException_DtorScalar(uint flags) {
    this->~CDSRegKeyException();
    if (flags & 1)
        ::operator delete(this);
    return this;
}
// !FUNC 0x00438140 END

// !FUNC 0x00437cd0 BEGIN
/* 437CD0-437D55 00085 */
void __stdcall CDSRegKeyException::ThrowFromWin32(uint status, CDsString path) {
    throw new CDSRegKeyException(status, path);
}
// !FUNC 0x00437cd0 END
