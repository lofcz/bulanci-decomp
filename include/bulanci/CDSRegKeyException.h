#pragma once

#include "CDSException.h"
#include "CDsString.h"

class CDSRegKeyException : public CDSException {
    LONG status;
    CDsString keyPath;
    CDsString message;

    CDSRegKeyException() : CDSException(), status(ERROR_SUCCESS) {}

public:
    DS_DECLARE_CLASS(CDSRegKeyException);

    virtual CDSObject* GetOwner() { return this; }

    CDSRegKeyException(LONG error, CDsString path);
    virtual const wchar_t* FormatMessage(const wchar_t* format);
    static __declspec(noreturn) void __stdcall ThrowFromWin32(LONG status, CDsString path);
};

C_ASSERT(sizeof(CDSRegKeyException) == 0x48);
