#include "CDSApiException.h"
#include "CDSClassRegistry.h"

ClassRegEntry apiExceptionClass(CDSApiException::ClassId, &exceptionClass, CDSApiException::CreateObject);

ClassRegEntry* CDSApiException::GetObjectClassTable() {
    return &apiExceptionClass;
}

const wchar_t* CDSApiException::FormatMessage(const wchar_t* format) {
    message.Format(format, CDsString::FromWin32Error(error));
    return message.c_str();
}
