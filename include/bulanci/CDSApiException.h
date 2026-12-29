#pragma once

#include "CDSException.h"
#include "CDsString.h"

class CDSApiException : public CDSException {
    CDsString message;
    DWORD error;

    explicit CDSApiException(DWORD code) throw()
        : CDSException(ApiError, GameText::ApiError, true), error(code) {}
    CDSApiException() throw() : CDSException(ApiError, GameText::ApiError, true), error(GetLastError()) {}

public:
    DS_DECLARE_CLASS(0x1a);

    virtual CDSObject* GetOwner() { return this; }
    virtual ClassRegEntry* GetObjectClassTable();

    virtual const wchar_t* FormatMessage(const wchar_t* format);
    static void ThrowLastError();
    static void ThrowFromWin32(DWORD code);
};

C_ASSERT(sizeof(CDSApiException) == 0x44);
