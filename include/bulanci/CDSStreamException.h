#ifndef _C_D_S_STREAM_EXCEPTION
#define _C_D_S_STREAM_EXCEPTION

#include "CDSException.h"
#include "CDsString.h"

extern "C" const CDSObject::Vtable CDSStreamException_vftable;

class CDSStreamException : public CDSTypedException {
    CDsString formattedMessage;
    CDsString systemMessage;
    CDsString streamName;
    uint operation;
    DWORD lastError;

public:
    CDSStreamException()
        : CDSTypedException(CDSStreamException_vftable), operation(0), lastError(0) {}

    // !DECL 0x0042ffe0 BEGIN
    /* 42FFE0 */ uchar* CDSStreamException_GetClassRegistry();
    // !DECL 0x0042ffe0 END
    // !DECL 0x00430000 BEGIN
    ~CDSStreamException();
    // !DECL 0x00430000 END
    // !DECL 0x004300f0 BEGIN
    /* 4300F0 */ CDSStreamException(uint operation, IDSStream* stream);
    // !DECL 0x004300f0 END
    // !DECL 0x004301b0 BEGIN
    /* 4301B0 */ CDSStreamException(uint operation, IDSStream* stream, DWORD error);
    // !DECL 0x004301b0 END
    // !DECL 0x00430360 BEGIN
    wchar_t* FormatMessage(const wchar_t* format);
    // !DECL 0x00430360 END
    // !DECL 0x00430a90 BEGIN
    static CDSStreamException* CDSStreamException_AllocateDefault();
    // !DECL 0x00430a90 END
    // !DECL 0x00430b20 BEGIN
    void* CDSStreamException_ScalarDeletingDtor(uint flags);
    // !DECL 0x00430b20 END
};

STATIC_ASSERT(sizeof(CDSStreamException) == 0x50);

#endif
