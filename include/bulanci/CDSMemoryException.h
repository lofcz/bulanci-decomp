#ifndef BULANCI_CDS_MEMORY_EXCEPTION_H
#define BULANCI_CDS_MEMORY_EXCEPTION_H

#include "CDSException.h"

class CDSMemoryException : public CDSException {
    static CDSMemoryException instance;

    uint requestedBytes;
    wchar_t message[256];

public:
    enum { ClassId = 5 };

    virtual CDSObject* GetOwner() { return this; }
    static void* __cdecl CreateObject();
    virtual const wchar_t* FormatMessage(const wchar_t* format);
    static void ThrowBadAlloc(uint bytes);
    CDSMemoryException() throw();
    virtual ClassRegEntry* GetObjectClassTable();
};
STATIC_ASSERT(sizeof(CDSMemoryException) == 0x240);

#endif
