#ifndef BULANCI_CDS_STREAM_EXCEPTION_H
#define BULANCI_CDS_STREAM_EXCEPTION_H

#include "CDSException.h"
#include "CDsString.h"

class CDSStreamException : public CDSException {
    enum { ErrorCode = 5, MessageIndex = 7 };

    CDsString formattedMessage;
    CDsString systemMessage;
    CDsString streamName;
    uint operation;
    DWORD lastError;

public:
    enum { ClassId = 7 };

    virtual CDSObject* GetOwner() { return this; }
    CDSStreamException()
        : CDSException(), operation(0), lastError(0) {}

    // !DECL 0x0042ffe0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0042ffe0 END
    // !DECL 0x00430000 BEGIN
    // !DECL 0x00430000 END
    // !DECL 0x004300f0 BEGIN
    CDSStreamException(uint operation, IDSStream* stream);
    // !DECL 0x004300f0 END
    // !DECL 0x004301b0 BEGIN
    CDSStreamException(uint operation, IDSStream* stream, DWORD error);
    // !DECL 0x004301b0 END
    // !DECL 0x00430360 BEGIN
    virtual const wchar_t* FormatMessage(const wchar_t* format);
    // !DECL 0x00430360 END
    // !DECL 0x00430a90 BEGIN
    static void* CreateObject();
    // !DECL 0x00430a90 END
    // !DECL 0x00430b20 BEGIN
    // !DECL 0x00430b20 END
};

STATIC_ASSERT(sizeof(CDSStreamException) == 0x50);

#endif
