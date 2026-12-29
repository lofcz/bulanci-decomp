#include "CDSDirectXException.h"

struct DirectDrawError {
    int code;
    const wchar_t* name;
};
extern const DirectDrawError directDrawErrors[53];

// !FUNC 0x0043b6f0 BEGIN
const wchar_t* CDSDirectXException::LookupHresultName(int result) {
    int i = sizeof(directDrawErrors) / sizeof(directDrawErrors[0]);
    do {
        --i;
        if (directDrawErrors[i].code == result)
            return directDrawErrors[i].name;
    } while (i);
    return 0;
}
// !FUNC 0x0043b6f0 END

// !FUNC 0x0043b720 BEGIN
const wchar_t* CDSDirectXException::ResolveMessage(uint context, uint result) {
    const wchar_t* description;
    switch (context) {
    case DirectDraw:
        break;
    case DirectSound:
        break;
    case DirectPlay:
        break;
    default:
        goto unknown;
    }
    description = LookupHresultName(result);
    if (description)
        return description;
unknown:
    return PTR_PTR_004afbbc[20];
}
// !FUNC 0x0043b720 END

// !FUNC 0x0043b750 BEGIN
/* 43B750-43B756 00006 */
uchar* CDSDirectXException::CDSDirectXException_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b83fc);
}
// !FUNC 0x0043b750 END

// !FUNC 0x0043b760 BEGIN
CDSDirectXException::~CDSDirectXException() {}
// !FUNC 0x0043b760 END

// !FUNC 0x0043b7c0 BEGIN
wchar_t* CDSDirectXException::CDSDirectXException_What(const wchar_t* format) {
    const wchar_t* name = 0;
    switch (context) {
    case DirectDraw: name = PTR_PTR_004afbbc[21]; break;
    case DirectSound: name = PTR_PTR_004afbbc[22]; break;
    case DirectPlay: name = PTR_PTR_004afbbc[23]; break;
    }
    message.Format(format, name, ResolveMessage(context, result));
    return message.Data() ? message.Data() : *reinterpret_cast<wchar_t**>(&PTR_DAT_004b0818);
}
// !FUNC 0x0043b7c0 END

// !FUNC 0x0043b820 BEGIN
void CDSDirectXException::CDSDirectXException_ThrowFromHresult(uint context, uint result) {
    CDSDirectXException* error = new CDSDirectXException(context, result);
    throw error;
}
// !FUNC 0x0043b820 END

// !FUNC 0x0043b8b0 BEGIN
void* __cdecl CDSDirectXException::CreateObject() {
    return new CDSDirectXException;
}
// !FUNC 0x0043b8b0 END

// !FUNC 0x0043b930 BEGIN
void* CDSDirectXException::CDSDirectXException_DtorScalar(uint flags) {
    this->~CDSDirectXException();
    if (flags & 1)
        ::operator delete(this);
    return this;
}
// !FUNC 0x0043b930 END

