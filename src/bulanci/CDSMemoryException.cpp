#include "CDSMemoryException.h"

extern "C" int __cdecl _swprintf(wchar_t*, const wchar_t*, ...);

// !FUNC 0x004349c0 BEGIN
/* 4349C0-4349DC 0001C */
wchar_t* CDSMemoryException::CDSMemoryException_What(const wchar_t* format) {
    _swprintf(message, format, requestedBytes);
    return message;
}
// !FUNC 0x004349c0 END

// !FUNC 0x00434a70 BEGIN
/* 434A70-434A8F 0001F */
void CDSMemoryException::CDSMemoryException_ctor() { STUB_BODY(); }
// !FUNC 0x00434a70 END

// !FUNC 0x00434a90 BEGIN
/* 434A90-434A96 00006 */
uchar* CDSMemoryException::CDSMemoryException_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b81d4);
}
// !FUNC 0x00434a90 END

