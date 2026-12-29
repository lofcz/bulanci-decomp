#include "CDSRegKeyException.h"
#include "CDSClassRegistry.h"

extern const wchar_t* emptyRegistryText;

ClassRegEntry CDSRegKeyException::classInfo(ClassId, &CDSException::classInfo, CreateObject);

ClassRegEntry* CDSRegKeyException::GetObjectClassTable() {
    return &classInfo;
}

CDSRegKeyException::CDSRegKeyException(uint error, CDsString path)
    : CDSException(RegistryError, GameText::RegistryError, true) {
    keyPath = path;
    status = error;
}

const wchar_t* CDSRegKeyException::FormatMessage(const wchar_t* format) {
    message.Format(format, keyPath, CDsString::FromWin32Error(status));
    return message.Data() ? message.Data() : emptyRegistryText;
}

void* __cdecl CDSRegKeyException::CreateObject() {
    return new CDSRegKeyException;
}

void __stdcall CDSRegKeyException::ThrowFromWin32(uint status, CDsString path) {
    throw new CDSRegKeyException(status, path);
}
