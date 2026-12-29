#include "CDSResourceException.h"
#include "GameText.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047d140 BEGIN
ClassRegEntry resourceExceptionClass(CDSResourceException::ClassId, &exceptionClass,
    CDSResourceException::CreateObject);
// !FUNC 0x0047d140 END

// !FUNC 0x0047e9e0 BEGIN
// !FUNC 0x0047e9e0 END

// !FUNC 0x00434350 BEGIN
const wchar_t* CDSResourceException::FormatMessage(const wchar_t* format) {
    message.Format(format, resourceKey);
    return message.c_str();
}
// !FUNC 0x00434350 END

// !FUNC 0x00434430 BEGIN
ClassRegEntry* CDSResourceException::GetObjectClassTable() {
    return &resourceExceptionClass;
}
// !FUNC 0x00434430 END

// !FUNC 0x00434440 BEGIN
// !FUNC 0x00434440 END

// !FUNC 0x004344a0 BEGIN
CDSResourceException::CDSResourceException() : CDSException(ErrorCode, GameText::ResourceNotFound, true) {
}
// !FUNC 0x004344a0 END

// !FUNC 0x004344d0 BEGIN
void* CDSResourceException::CreateObject() {
    return new CDSResourceException;
}
// !FUNC 0x004344d0 END

// !FUNC 0x004348e0 BEGIN
// !FUNC 0x004348e0 END

// !FUNC 0x00434400 BEGIN
CDSResourceException::CDSResourceException(uint key)
    : CDSException(ErrorCode, GameText::ResourceNotFound, true) {
    resourceKey = key;
}
// !FUNC 0x00434400 END

// !FUNC 0x004346f0 BEGIN
void CDSResourceException::ThrowMissingResource(uint key) {
    throw new CDSResourceException(key);
}
// !FUNC 0x004346f0 END
