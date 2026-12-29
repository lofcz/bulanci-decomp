#pragma once

#include "CDSException.h"
#include "IDSStream.h"

class CDSStreamException : public CDSException {
    CDsString formattedMessage;
    CDsString systemMessage;
    CDsString streamName;
    uint operation;
    DWORD lastError;
public:
    enum { ClassId = 7 };
    static ClassRegEntry classInfo;

    CDSStreamException()
        : CDSException(), operation(IDSStream::OpenError), lastError(ERROR_SUCCESS) {}
    CDSStreamException(uint operation, IDSStream* stream);
    CDSStreamException(uint operation, IDSStream* stream, DWORD error);

    static void ThrowLastError(uint operation, IDSStream* stream);
    static void Throw(uint operation, IDSStream* stream, DWORD error = ERROR_SUCCESS);

    virtual CDSObject* GetOwner() { return this; }
    virtual ClassRegEntry* GetObjectClassTable();
    virtual const wchar_t* FormatMessage(const wchar_t* format);
    static void* CreateObject();
};

STATIC_ASSERT(sizeof(CDSStreamException) == 0x50);
