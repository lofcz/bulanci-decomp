#pragma once

#include "CDSException.h"
#include "CDsString.h"

class CDSResourceException : public CDSException {
    uint resourceId;
    CDsString message;

public:
    DS_DECLARE_CLASS(CDSResourceException);

    CDSResourceException();
    explicit CDSResourceException(uint key);

    virtual CDSObject* GetOwner() { return this; }
    static void ThrowMissingResource(uint key);
    virtual const wchar_t* FormatMessage(const wchar_t* format);
};

C_ASSERT(sizeof(CDSResourceException) == 0x44);
