#ifndef _C_D_S_DIRECT_X_EXCEPTION
#define _C_D_S_DIRECT_X_EXCEPTION

#include "CDSException.h"
#include "CDsString.h"

class CDSDirectXException : public CDSException {
    enum Context { DirectDraw, DirectSound, DirectPlay };
    static const Vtable classVtable;
    CDsString message;
    uint context;
    uint result;

    CDSDirectXException() : CDSException(classVtable) {}
    CDSDirectXException(uint kind, uint hr)
        : CDSException(classVtable, 15, 3, 1), context(kind), result(hr) {}

public:
    // !DECL 0x0043b6f0 BEGIN
    static const wchar_t* LookupHresultName(int result);
    // !DECL 0x0043b6f0 END
    // !DECL 0x0043b720 BEGIN
    static const wchar_t* ResolveMessage(uint context, uint result);
    // !DECL 0x0043b720 END
    // !DECL 0x0043b750 BEGIN
    /* 43B750 */ uchar* CDSDirectXException_GetClassTable();
    // !DECL 0x0043b750 END
    // !DECL 0x0043b760 BEGIN
    ~CDSDirectXException();
    // !DECL 0x0043b760 END
    // !DECL 0x0043b7c0 BEGIN
    wchar_t* CDSDirectXException_What(const wchar_t* format);
    // !DECL 0x0043b7c0 END
    // !DECL 0x0043b820 BEGIN
    static void CDSDirectXException_ThrowFromHresult(uint context, uint result);
    // !DECL 0x0043b820 END
    // !DECL 0x0043b8b0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0043b8b0 END
    // !DECL 0x0043b930 BEGIN
    void* CDSDirectXException_DtorScalar(uint flags);
    // !DECL 0x0043b930 END
};

STATIC_ASSERT(sizeof(CDSDirectXException) == 0x48);
#endif
