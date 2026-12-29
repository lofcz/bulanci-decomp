#include "CDSApiException.h"

// !FUNC 0x00434b00 BEGIN
/* 434B00-434B06 00006 */
uchar* CDSApiException::CDSApiException_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b81e8);
}
// !FUNC 0x00434b00 END

// !FUNC 0x00434b20 BEGIN
/* 434B20-434B76 00056 */
CDSApiException::~CDSApiException() {}
// !FUNC 0x00434b20 END

// !FUNC 0x00434c70 BEGIN
/* 434C70-434CF4 00084 */
wchar_t* CDSApiException::CDSApiException_What(const wchar_t* format) {
    message.Format(format, CDsString::FromWin32Error(error));
    return message.Data() ? message.Data() : *reinterpret_cast<wchar_t**>(&PTR_DAT_004aff3c);
}
// !FUNC 0x00434c70 END

// !FUNC 0x00434d00 BEGIN
/* 434D00-434D4C 0004C */
void CDSApiException::CDSApiException_ThrowFromGetLastError() { STUB_BODY(); }
// !FUNC 0x00434d00 END

// !FUNC 0x00434d50 BEGIN
/* 434D50-434D9A 0004A */
void CDSApiException::CDSApiException_ThrowFromWin32(uint code) { STUB_BODY(); }
// !FUNC 0x00434d50 END

// !FUNC 0x00434e10 BEGIN
/* 434E10-434E2E 0001E */
// Q14: Explicit scalar deleting destructor.
void* CDSApiException::CDSApiException_DtorScalar(uint flags) {
    this->~CDSApiException();
    if (flags & 1)
        ::operator delete(this);
    return this;
}
// !FUNC 0x00434e10 END

