#include "CDSMemoryException.h"
#include "CDSClassRegistry.h"

extern "C" int __cdecl _swprintf(wchar_t*, const wchar_t*, ...);

// !FUNC 0x0047d290 BEGIN
// VC8 initializes the preallocated exception and registers its cleanup.
CDSMemoryException CDSMemoryException::instance;
// !FUNC 0x0047d290 END

// !FUNC 0x0047ea50 BEGIN
// VC8 emits the atexit callback for instance.
// !FUNC 0x0047ea50 END

// !FUNC 0x0047d2d0 BEGIN
ClassRegEntry memoryExceptionClass(0x5, &DAT_004b81c0, CDSMemoryException::CreateObject);
// !FUNC 0x0047d2d0 END

// !FUNC 0x0047ea70 BEGIN
// VC8 generates the cleanup for memoryExceptionClass.
// !FUNC 0x0047ea70 END

// !FUNC 0x004349c0 BEGIN
/* 4349C0-4349DC 0001C */
const wchar_t* CDSMemoryException::FormatMessage(const wchar_t* format) {
    _swprintf(message, format, requestedBytes);
    return message;
}
// !FUNC 0x004349c0 END

// !FUNC 0x004349e0 BEGIN
void CDSMemoryException::ThrowBadAlloc(uint bytes) {
    instance.requestedBytes = bytes;
    throw &instance;
}
// !FUNC 0x004349e0 END

// !FUNC 0x00434a70 BEGIN
/* 434A70-434A8F 0001F */
CDSMemoryException::CDSMemoryException() throw() : CDSException(1, 1, 0) {
    requestedBytes = 0;
}
// !FUNC 0x00434a70 END

// !FUNC 0x00434a90 BEGIN
/* 434A90-434A96 00006 */
char** CDSMemoryException::GetObjectClassTable() {
    return reinterpret_cast<char**>(&memoryExceptionClass);
}
// !FUNC 0x00434a90 END

// !FUNC 0x00434aa0 BEGIN
void* __cdecl CDSMemoryException::CreateObject() {
    return new CDSMemoryException;
}
// !FUNC 0x00434aa0 END

