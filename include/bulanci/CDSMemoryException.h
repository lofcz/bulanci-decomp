#pragma once

#include "CDSException.h"

class CDSMemoryException : public CDSException {
    static CDSMemoryException instance;

    uint requestedBytes;
    wchar_t message[256];

public:
    DS_DECLARE_CLASS(5);

    virtual CDSObject* GetOwner() { return this; }
    virtual const wchar_t* FormatMessage(const wchar_t* format);
    static void ThrowBadAlloc(uint bytes);
    CDSMemoryException() throw();
    virtual ClassRegEntry* GetObjectClassTable();
};
C_ASSERT(sizeof(CDSMemoryException) == 0x240);
