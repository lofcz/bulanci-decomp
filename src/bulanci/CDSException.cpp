#include "CDSException.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CDSApiException.h"
#include "CDSSimpleException.h"

extern "C" int __cdecl _swprintf(wchar_t*, const wchar_t*, ...);

ClassRegEntry exceptionClass(CDSException::ClassId, &objectClass, 0);

void CDSException::ReleaseObject() {
    if (autoDelete)
        delete this;
}

CDSException::CDSException() {
    errorCode = NoError;
    autoDelete = true;
    cachedMessage = 0;
    messageIndex = GameText::Empty;
}

ClassRegEntry* CDSException::GetObjectClassTable() {
    return &exceptionClass;
}

CDSException::CDSException(uint code, uint textId, uchar deleteOnRelease) {
    errorCode = code;
    autoDelete = deleteOnRelease;
    cachedMessage = 0;
    messageIndex = textId;
}

const wchar_t* CDSException::CDSException_GetMessageW() {
    if (!cachedMessage) {
        const wchar_t* format = gameTexts[messageIndex];
        if (format) {
            cachedMessage = FormatMessage(format);
        } else {
            _swprintf(fallbackMessage, L"Exception %d", errorCode);
            cachedMessage = fallbackMessage;
        }
    }
    return cachedMessage;
}

void CDSApiException::CDSApiException_ThrowFromGetLastError() {
    throw new CDSApiException();
}

void CDSApiException::CDSApiException_ThrowFromWin32(uint code) {
    throw new CDSApiException(code);
}

void* CDSSimpleException::CreateObject() {
    return new CDSSimpleException;
}

void* __cdecl CDSApiException::CreateObject() {
    return new CDSApiException;
}
