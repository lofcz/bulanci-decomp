#pragma once

#include "CDSObject.h"
#include "GameText.h"

class CDSException : public CDSObject {
public:
    enum { ClassId = 4 };
    static ClassRegEntry classInfo;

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

private:
    bool autoDelete;
    const wchar_t* cachedMessage;
    Error errorCode;
    GameText::Id messageIndex;
    wchar_t fallbackMessage[20];
public:
    virtual const wchar_t* FormatMessage(const wchar_t* format) = 0;
    CDSException();
    CDSException(Error code, GameText::Id textId, bool deleteOnRelease);

    Error GetErrorCode() const { return errorCode; }
    GameText::Id GetMessageId() const { return messageIndex; }
    virtual void ReleaseObject();
    virtual ClassRegEntry* GetObjectClassTable();

    const wchar_t* GetMessageText();
};

STATIC_ASSERT(sizeof(CDSException) == 0x3c);
