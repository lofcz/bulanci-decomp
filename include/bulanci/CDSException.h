#ifndef BULANCI_CDS_EXCEPTION_H
#define BULANCI_CDS_EXCEPTION_H

#include "CDSObject.h"
#include "GameText.h"

class CDSException : public CDSObject {
    uchar autoDelete;
    const wchar_t* cachedMessage;
    uint errorCode;
    uint messageIndex;
    wchar_t fallbackMessage[20];

public:
    enum { ClassId = 4 };

    enum Error {
        NoError = 0,
        OutOfMemory = 1,
        NoFactory = 2,
        NoInterface = 3,
        Cancelled = 4,
        FileError = 5,
        ResourceNotFound = 6,
        InvalidTime = 7,
        RegistryError = 8,
        InvalidFormat = 9,
        CollectionError = 11,
        CorruptJpeg = 13,
        ApiError = 14,
        DirectXError = 15,
        RegistrationFailed = 18,
        Quit = 20,
        QueueUnderflow = 21,
        QueueOverflow = 22,
        InvalidIndex = 23,
        PlayerLeft = 2000,
        JoinRejected = 2001,
        DirectInputError = 2003
    };

    virtual const wchar_t* FormatMessage(const wchar_t* format) = 0;
    CDSException();
    CDSException(uint code, uint textId, uchar deleteOnRelease);

    uint GetErrorCode() const { return errorCode; }
    virtual void ReleaseObject();
    virtual ClassRegEntry* GetObjectClassTable();

    const wchar_t* CDSException_GetMessageW();
};

STATIC_ASSERT(sizeof(CDSException) == 0x3c);

#endif
