#include "CDSMemoryException.h"
#include "CDSClassRegistry.h"
#include <wchar.h>

ClassRegEntry CDSMemoryException::classInfo(ClassId, &CDSException::classInfo, CreateObject);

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
    return &classInfo;
}

void* __cdecl CDSMemoryException::CreateObject() {
    return new CDSMemoryException;
}
