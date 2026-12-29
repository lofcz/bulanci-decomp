#pragma once

#include "CDSException.h"
#include "CDsString.h"

class CDSRegKeyException : public CDSException {
    LONG status;
    CDsString keyPath;
    CDsString message;

    CDSRegKeyException() : CDSException(), status(ERROR_SUCCESS) {}
public:
    enum { ClassId = 0xd };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner() { return this; }
    virtual ClassRegEntry* GetObjectClassTable();

    CDSRegKeyException(LONG error, CDsString path);
    virtual const wchar_t* FormatMessage(const wchar_t* format);
    static __declspec(noreturn) void __stdcall ThrowFromWin32(LONG status, CDsString path);
    static void* __cdecl CreateObject();
};

STATIC_ASSERT(sizeof(CDSRegKeyException) == 0x48);
