#ifndef BULANCI_CDS_API_EXCEPTION_H
#define BULANCI_CDS_API_EXCEPTION_H

#include "CDSException.h"
#include "CDsString.h"

extern "C" __declspec(dllimport) DWORD __stdcall GetLastError();

class CDSApiException : public CDSException {
    CDsString message;
    DWORD error;

    explicit CDSApiException(DWORD code)
        : CDSException(ApiError, GameText::ApiError, true), error(code) {}
    CDSApiException()
        : CDSException(ApiError, GameText::ApiError, true), error(GetLastError()) {}

public:
    enum { ClassId = 0x1a };

    virtual CDSObject* GetOwner() { return this; }
    static void* __cdecl CreateObject();
    virtual ClassRegEntry* GetObjectClassTable();

    virtual const wchar_t* FormatMessage(const wchar_t* format);
    static void CDSApiException_ThrowFromGetLastError();
    static void CDSApiException_ThrowFromWin32(uint code);
};

STATIC_ASSERT(sizeof(CDSApiException) == 0x44);

#endif
