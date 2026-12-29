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
