#ifndef BULANCI_CDS_RESOURCE_EXCEPTION_H
#define BULANCI_CDS_RESOURCE_EXCEPTION_H

#include "CDSException.h"
#include "CDsString.h"

class CDSResourceException : public CDSException {
    enum { ErrorCode = 6, MessageIndex = 8 };

    uint resourceKey;
    CDsString message;

public:
    enum { ClassId = 0xa };

    virtual CDSObject* GetOwner() { return this; }
    // !DECL 0x004346f0 BEGIN
    static void ThrowMissingResource(uint key);
    // !DECL 0x004346f0 END
    // !DECL 0x00434350 BEGIN
    virtual const wchar_t* FormatMessage(const wchar_t* format);
    // !DECL 0x00434350 END
    // !DECL 0x00434430 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00434430 END
    // !DECL 0x00434440 BEGIN
    // !DECL 0x00434440 END
    // !DECL 0x004344a0 BEGIN
    CDSResourceException();
    // !DECL 0x004344a0 END
    // !DECL 0x004344d0 BEGIN
    static void* CreateObject();
    // !DECL 0x004344d0 END
    // !DECL 0x004348e0 BEGIN
    // !DECL 0x004348e0 END

    // !DECL 0x00434400 BEGIN
    explicit CDSResourceException(uint key);
    // !DECL 0x00434400 END
};

STATIC_ASSERT(sizeof(CDSResourceException) == 0x44);

#endif
