#include "CDSSimpleException.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDSSimpleException::classInfo(ClassId, &CDSException::classInfo, CreateObject);

ClassRegEntry* CDSSimpleException::GetObjectClassTable() {
    return &classInfo;
}

const wchar_t* CDSSimpleException::FormatMessage(const wchar_t* message) {
    return message;
}

void CDSSimpleException::Throw(Error code, GameText::Id textId) {
    CDSSimpleException* error = new CDSSimpleException(code, textId);
    throw error;
}
