#pragma once

#include "CDSException.h"

class CDSSimpleException : public CDSException {
    CDSSimpleException() throw() : CDSException() {}
    CDSSimpleException(Error code, GameText::Id textId) throw()
        : CDSException(code, textId, true) {}
public:
    enum { ClassId = 6 };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner() { return this; }
    static void* CreateObject();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual const wchar_t* FormatMessage(const wchar_t* message);
    static void Throw(Error code, GameText::Id textId);
};
STATIC_ASSERT(sizeof(CDSSimpleException) == 0x3c);
