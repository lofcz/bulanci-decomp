#pragma once

#include "CDSException.h"

class CDSMemoryException : public CDSException {
    static CDSMemoryException instance;

    uint requestedBytes;
    wchar_t message[256];

public:
    DS_DECLARE_CLASS(CDSMemoryException);

    virtual CDSObject* GetOwner() { return this; }
    virtual const wchar_t* FormatMessage(const wchar_t* format);
    static void ThrowBadAlloc(uint bytes);
    CDSMemoryException() throw();
};
C_ASSERT(sizeof(CDSMemoryException) == 0x240);
