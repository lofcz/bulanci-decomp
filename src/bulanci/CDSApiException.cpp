#include "CDSApiException.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047d300 BEGIN
/* 47D300-47D322 00022 */
ClassRegEntry apiExceptionClass(0x1a, &DAT_004b81c0, CDSApiException::CreateObject);
// !FUNC 0x0047d300 END

// !FUNC 0x0047ea80 BEGIN
/* 47EA80-47EA81 00001 */
// Compiler-generated exit callback for apiExceptionClass.
// !FUNC 0x0047ea80 END

// !FUNC 0x00434b00 BEGIN
/* 434B00-434B06 00006 */
char** CDSApiException::GetObjectClassTable() {
    return reinterpret_cast<char**>(&apiExceptionClass);
}
// !FUNC 0x00434b00 END

// !FUNC 0x00434c70 BEGIN
/* 434C70-434CF4 00084 */
const wchar_t* CDSApiException::FormatMessage(const wchar_t* format) {
    message.Format(format, CDsString::FromWin32Error(error));
    return message.Data() ? message.Data() : *reinterpret_cast<wchar_t**>(&PTR_DAT_004aff3c);
}
// !FUNC 0x00434c70 END
