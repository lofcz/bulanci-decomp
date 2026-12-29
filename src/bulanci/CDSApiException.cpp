#include "CDSApiException.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDSApiException::classInfo(ClassId, &CDSException::classInfo, CreateObject);

ClassRegEntry* CDSApiException::GetObjectClassTable() {
    return &classInfo;
}

const wchar_t* CDSApiException::FormatMessage(const wchar_t* format) {
    message.Format(format, CDsString::FromWin32Error(error));
    return message.c_str();
}

void CDSApiException::ThrowLastError() {
    CDSApiException* exception = new CDSApiException();
    throw exception;
}

void CDSApiException::ThrowFromWin32(DWORD code) {
    CDSApiException* exception = new CDSApiException(code);
    throw exception;
}

void* __cdecl CDSApiException::CreateObject() {
    return new CDSApiException;
}
