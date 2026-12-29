#include "CDSSimpleException.h"

// !FUNC 0x00434ac0 BEGIN
/* 434AC0-434AC6 00006 */
uchar* CDSSimpleException::CDSSimpleException_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b81fc);
}
// !FUNC 0x00434ac0 END

// !FUNC 0x00434ad0 BEGIN
/* 434AD0-434AD7 00007 */
const wchar_t* CDSSimpleException::CDSSimpleException_What(const wchar_t* message) {
    return message;
}
// !FUNC 0x00434ad0 END

// !FUNC 0x00434c20 BEGIN
/* 434C20-434C63 00043 */
void CDSSimpleException::CDSSimpleException_Throw(uint code, uint index) {
    CDSSimpleException* exception = new CDSSimpleException(code, index);
    throw exception;
}
// !FUNC 0x00434c20 END

