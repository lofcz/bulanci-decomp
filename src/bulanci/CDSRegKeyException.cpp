#include "CDSRegKeyException.h"
#include "CDSClassRegistry.h"
#include "CDSRegKey.h"

ClassRegEntry CDSRegKeyException::classInfo(ClassId, &CDSException::classInfo, CreateObject);

ClassRegEntry* CDSRegKeyException::GetObjectClassTable() {
    return &classInfo;
}

CDSRegKeyException::CDSRegKeyException(LONG error, CDsString path)
    : CDSException(RegistryError, GameText::RegistryError, true) {
    keyPath = path;
    status = error;
}

const wchar_t* CDSRegKeyException::FormatMessage(const wchar_t* format) {
    message.Format(format, keyPath, CDsString::FromWin32Error(status));
    return CDSRegKey::TextOrEmpty(message);
}

void* __cdecl CDSRegKeyException::CreateObject() {
    return new CDSRegKeyException;
}

void __stdcall CDSRegKeyException::ThrowFromWin32(LONG status, CDsString path) {
    throw new CDSRegKeyException(status, path);
}
