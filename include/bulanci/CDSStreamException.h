#pragma once

#include "CDSException.h"
#include "IDSStream.h"

class CDSStreamException : public CDSException {
    CDsString formattedMessage;
    CDsString systemMessage;
    CDsString streamName;
    IDSStream::OperationError operation;
    DWORD lastError;

public:
    DS_DECLARE_CLASS(7);

    CDSStreamException() : CDSException(), operation(IDSStream::OpenError), lastError(ERROR_SUCCESS) {}
    CDSStreamException(IDSStream::OperationError operation, IDSStream* stream);
    CDSStreamException(IDSStream::OperationError operation, IDSStream* stream, DWORD error);

    static void ThrowLastError(IDSStream::OperationError operation, IDSStream* stream);
    static void Throw(IDSStream::OperationError operation, IDSStream* stream, DWORD error = ERROR_SUCCESS);

    virtual CDSObject* GetOwner() { return this; }
    virtual ClassRegEntry* GetObjectClassTable();
    virtual const wchar_t* FormatMessage(const wchar_t* format);
};

C_ASSERT(sizeof(CDSStreamException) == 0x50);
