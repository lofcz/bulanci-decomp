#pragma once

#include "CDSException.h"
#include "CDsString.h"

class CDSDirectXException : public CDSException {
public:
    enum Context { DirectDraw, DirectSound, DirectPlay };
private:
    CDsString message;
    uint context;
    uint result;

    CDSDirectXException() : CDSException() {}
    CDSDirectXException(uint kind, uint hr)
        : CDSException(15, 3, 1), context(kind), result(hr) {}
public:
    virtual CDSObject* GetOwner() { return this; }
    static const wchar_t* LookupHresultName(int result);
    static const wchar_t* ResolveMessage(uint context, uint result);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual const wchar_t* FormatMessage(const wchar_t* format);
    static void CDSDirectXException_ThrowFromHresult(uint context, uint result);
    static void* __cdecl CreateObject();
};

STATIC_ASSERT(sizeof(CDSDirectXException) == 0x48);
