#ifndef BULANCI_CDS_REG_KEY_EXCEPTION_H
#define BULANCI_CDS_REG_KEY_EXCEPTION_H

#include "CDSException.h"
#include "CDsString.h"

class CDSRegKeyException : public CDSException {
    LSTATUS status;
    CDsString keyPath;
    CDsString message;

    CDSRegKeyException() : CDSException(), status(ERROR_SUCCESS) {}

public:
    enum { ClassId = 0xd };

    virtual CDSObject* GetOwner() { return this; }
    virtual ClassRegEntry* GetObjectClassTable();

    CDSRegKeyException(uint error, CDsString path);
    virtual const wchar_t* FormatMessage(const wchar_t* format);
    static __declspec(noreturn) void __stdcall ThrowFromWin32(uint status, CDsString path);
    static void* __cdecl CreateObject();
};

STATIC_ASSERT(sizeof(CDSRegKeyException) == 0x48);

#endif
