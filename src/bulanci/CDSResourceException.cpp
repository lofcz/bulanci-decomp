#include "CDSResourceException.h"

// !FUNC 0x00434350 BEGIN
/* 434350-434375 00025 */
wchar_t* CDSResourceException::CDSResourceException_What(const wchar_t* format) {
    message.Format(format, resourceId);
    return message.Data() ? message.Data() : *reinterpret_cast<wchar_t**>(&PTR_DAT_004afed0);
}
// !FUNC 0x00434350 END

// !FUNC 0x00434430 BEGIN
/* 434430-434436 00006 */
uchar* CDSResourceException::CDSResourceException_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b7f14);
}
// !FUNC 0x00434430 END

// !FUNC 0x00434440 BEGIN
/* 434440-434496 00056 */
CDSResourceException::~CDSResourceException() {}
// !FUNC 0x00434440 END

// !FUNC 0x004344a0 BEGIN
/* 4344A0-4344BF 0001F */
CDSResourceException::CDSResourceException() : CDSTypedException(classVtable, 6, 8, 1) {
}
// !FUNC 0x004344a0 END

// !FUNC 0x004348e0 BEGIN
/* 4348E0-4348FE 0001E */
void* CDSResourceException::CDSResourceException_DtorScalar(uint flags) {
    this->~CDSResourceException();
    if (flags & 1)
        ::operator delete(this);
    return this;
}
// !FUNC 0x004348e0 END

// !FUNC 0x00434400 BEGIN
/* 434400-434428 00028 */
CDSResourceException::CDSResourceException(uint resource) : CDSTypedException(classVtable, 6, 8, 1) {
    resourceId = resource;
}
// !FUNC 0x00434400 END

// !FUNC 0x004346f0 BEGIN
/* 4346F0-434759 00069 */
void CDSResourceException::ThrowMissingResource(uint key) {
    throw new CDSResourceException(key);
}
// !FUNC 0x004346f0 END
