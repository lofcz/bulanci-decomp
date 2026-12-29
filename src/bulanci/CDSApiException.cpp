#include "CDSApiException.h"

// !FUNC 0x00434b00 BEGIN
/* 434B00-434B06 00006 */
char** CDSApiException::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b81e8);
}
// !FUNC 0x00434b00 END

// !FUNC 0x00434c70 BEGIN
/* 434C70-434CF4 00084 */
const wchar_t* CDSApiException::FormatMessage(const wchar_t* format) {
    message.Format(format, CDsString::FromWin32Error(error));
    return message.Data() ? message.Data() : *reinterpret_cast<wchar_t**>(&PTR_DAT_004aff3c);
}
// !FUNC 0x00434c70 END
