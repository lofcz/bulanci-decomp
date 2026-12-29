#pragma once

#include "CDSException.h"
#include "CDsString.h"

class CDSApiException : public CDSException {
    CDsString message;
    DWORD error;

    explicit CDSApiException(DWORD code) throw()
        : CDSException(ApiError, GameText::ApiError, true), error(code) {}
    CDSApiException() throw()
        : CDSException(ApiError, GameText::ApiError, true), error(GetLastError()) {}
public:
    enum { ClassId = 0x1a };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner() { return this; }
    static void* __cdecl CreateObject();
    virtual ClassRegEntry* GetObjectClassTable();

    virtual const wchar_t* FormatMessage(const wchar_t* format);
    static void ThrowLastError();
    static void ThrowFromWin32(DWORD code);
};

STATIC_ASSERT(sizeof(CDSApiException) == 0x44);
