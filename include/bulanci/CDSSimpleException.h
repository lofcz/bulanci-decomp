#pragma once

#include "CDSException.h"

class CDSSimpleException : public CDSException {
    CDSSimpleException() throw() : CDSException() {}
    CDSSimpleException(Error code, GameText::Id textId) throw() : CDSException(code, textId, true) {}

public:
    DS_DECLARE_CLASS(6);

    virtual CDSObject* GetOwner() { return this; }
    virtual ClassRegEntry* GetObjectClassTable();
    virtual const wchar_t* FormatMessage(const wchar_t* message);
    static void Throw(Error code, GameText::Id textId);
};
C_ASSERT(sizeof(CDSSimpleException) == 0x3c);
