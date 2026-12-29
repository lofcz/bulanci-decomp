#include "CDSException.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CDSSimpleException.h"
#include <wchar.h>

ClassRegEntry CDSException::classInfo(ClassId, &CDSObject::classInfo, 0);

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
    return &classInfo;
}

CDSException::CDSException(Error code, GameText::Id textId, bool deleteOnRelease) {
    errorCode = code;
    autoDelete = deleteOnRelease;
    cachedMessage = 0;
    messageIndex = textId;
}

const wchar_t* CDSException::GetMessageText() {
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

void* CDSSimpleException::CreateObject() {
    return new CDSSimpleException;
}
