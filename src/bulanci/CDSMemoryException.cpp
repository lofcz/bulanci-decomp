#include "CDSMemoryException.h"
#include "CDSClassRegistry.h"
#include <wchar.h>

DS_IMPLEMENT_CLASS(CDSMemoryException, CDSException);

const wchar_t* CDSMemoryException::FormatMessage(const wchar_t* format) {
    _swprintf(message, format, requestedBytes);
    return message;
}

void CDSMemoryException::ThrowBadAlloc(uint bytes) {
    instance.requestedBytes = bytes;
    throw &instance;
}

CDSMemoryException::CDSMemoryException() throw()
    : CDSException(OutOfMemory, GameText::OutOfMemory, false), requestedBytes(0) {}
