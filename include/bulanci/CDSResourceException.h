#ifndef BULANCI_CDS_RESOURCE_EXCEPTION_H
#define BULANCI_CDS_RESOURCE_EXCEPTION_H

#include "CDSException.h"
#include "CDsString.h"

class CDSResourceException : public CDSException {
    uint resourceKey;
    CDsString message;

public:
    enum { ClassId = 0xa };

    CDSResourceException();
    explicit CDSResourceException(uint key);

    virtual CDSObject* GetOwner() { return this; }
    static void ThrowMissingResource(uint key);
    virtual const wchar_t* FormatMessage(const wchar_t* format);
    virtual ClassRegEntry* GetObjectClassTable();
    static void* CreateObject();
};

STATIC_ASSERT(sizeof(CDSResourceException) == 0x44);

#endif
