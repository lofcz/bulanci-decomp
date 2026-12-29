#ifndef BULANCI_CDS_SIMPLE_EXCEPTION_H
#define BULANCI_CDS_SIMPLE_EXCEPTION_H

#include "CDSException.h"

class CDSSimpleException : public CDSException {
    CDSSimpleException() throw() : CDSException() {}
    CDSSimpleException(uint code, uint textId) throw()
        : CDSException(code, textId, true) {}

public:
    enum { ClassId = 6 };

    enum Message {
        BadFileFormat = GameText::InvalidFileFormat,
        CannotGrow = GameText::CannotAddItem,
        DamagedJpeg = GameText::InvalidJpeg,
        CannotRegister = GameText::RegistrationFailed
    };

    virtual CDSObject* GetOwner() { return this; }
    static void* CreateObject();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual const wchar_t* FormatMessage(const wchar_t* message);
    static void CDSSimpleException_Throw(uint code, uint textId);
};
STATIC_ASSERT(sizeof(CDSSimpleException) == 0x3c);

#endif
