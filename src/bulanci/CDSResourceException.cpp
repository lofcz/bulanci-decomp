#include "CDSResourceException.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDSResourceException::classInfo(ClassId, &CDSException::classInfo,
    CreateObject);

const wchar_t* CDSResourceException::FormatMessage(const wchar_t* format) {
    message.Format(format, resourceKey);
    return message.c_str();
}

ClassRegEntry* CDSResourceException::GetObjectClassTable() {
    return &classInfo;
}

CDSResourceException::CDSResourceException()
    : CDSException(ResourceNotFound, GameText::ResourceNotFound, true) {
}

void* CDSResourceException::CreateObject() {
    return new CDSResourceException;
}

CDSResourceException::CDSResourceException(uint key)
    : CDSException(ResourceNotFound, GameText::ResourceNotFound, true) {
    resourceKey = key;
}

void CDSResourceException::ThrowMissingResource(uint key) {
    throw new CDSResourceException(key);
}
