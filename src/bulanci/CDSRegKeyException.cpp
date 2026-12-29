#include "CDSRegKeyException.h"
#include "CDSClassRegistry.h"
#include "CDSRegKey.h"

DS_IMPLEMENT_CLASS(CDSRegKeyException, CDSException);

CDSRegKeyException::CDSRegKeyException(LONG error, CDsString path)
    : CDSException(RegistryError, GameText::RegistryError, true) {
    keyPath = path;
    status = error;
}

const wchar_t* CDSRegKeyException::FormatMessage(const wchar_t* format) {
    message.Format(format, keyPath, CDsString::FromWin32Error(status));
    return CDSRegKey::TextOrEmpty(message);
}

void __stdcall CDSRegKeyException::ThrowFromWin32(LONG status, CDsString path) {
    throw new CDSRegKeyException(status, path);
}
