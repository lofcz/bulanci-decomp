#include "CDSMemoryException.h"
#include "CDSClassRegistry.h"

extern "C" int __cdecl _swprintf(wchar_t*, const wchar_t*, ...);

ClassRegEntry memoryExceptionClass(CDSMemoryException::ClassId, &exceptionClass, CDSMemoryException::CreateObject);

const wchar_t* CDSMemoryException::FormatMessage(const wchar_t* format) {
    _swprintf(message, format, requestedBytes);
    return message;
}

void CDSMemoryException::ThrowBadAlloc(uint bytes) {
    instance.requestedBytes = bytes;
    throw &instance;
}

CDSMemoryException::CDSMemoryException() throw()
    : CDSException(OutOfMemory, GameText::OutOfMemory, false), requestedBytes(0) {
}

ClassRegEntry* CDSMemoryException::GetObjectClassTable() {
    return &memoryExceptionClass;
}

void* __cdecl CDSMemoryException::CreateObject() {
    return new CDSMemoryException;
}

