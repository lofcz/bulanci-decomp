#include "CDSSimpleException.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047d330 BEGIN
/* 47D330-47D352 00022 */
ClassRegEntry simpleExceptionClass(6, &DAT_004b81c0, CDSSimpleException::CreateObject);
// !FUNC 0x0047d330 END

// !FUNC 0x0047ea90 BEGIN
/* 47EA90-47EA91 00001 */
// VC8 exit callback for simpleExceptionClass.
// !FUNC 0x0047ea90 END

// !FUNC 0x00434ac0 BEGIN
/* 434AC0-434AC6 00006 */
uchar* CDSSimpleException::CDSSimpleException_GetClassTable() {
    return reinterpret_cast<uchar*>(&simpleExceptionClass);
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

