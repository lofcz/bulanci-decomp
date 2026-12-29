#include "CDSSimpleException.h"
#include "CDSClassRegistry.h"

ClassRegEntry simpleExceptionClass(CDSSimpleException::ClassId, &exceptionClass, CDSSimpleException::CreateObject);

ClassRegEntry* CDSSimpleException::GetObjectClassTable() {
    return &simpleExceptionClass;
}

const wchar_t* CDSSimpleException::FormatMessage(const wchar_t* message) {
    return message;
}

void CDSSimpleException::CDSSimpleException_Throw(uint code, uint textId) {
    CDSSimpleException* error = new CDSSimpleException(code, textId);
    throw error;
}

