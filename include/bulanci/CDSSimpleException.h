#ifndef _C_D_S_SIMPLE_EXCEPTION
#define _C_D_S_SIMPLE_EXCEPTION

#include "CDSException.h"

class CDSSimpleException : public CDSException {
    CDSSimpleException() throw() : CDSException() {}
    CDSSimpleException(uint code, uint index) throw() : CDSException(code, index, 1) {}
public:
    virtual CDSObject* GetOwner() { return this; }
    // !DECL 0x00434da0 BEGIN
    /* 434DA0 */ static void* CreateObject();
    // !DECL 0x00434da0 END
	// !DECL 0x00434ac0 BEGIN
	/* 434AC0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00434ac0 END
	// !DECL 0x00434ad0 BEGIN
	/* 434AD0 */ virtual const wchar_t* FormatMessage(const wchar_t* message);
	// !DECL 0x00434ad0 END
	// !DECL 0x00434c20 BEGIN
	/* 434C20 */ static void CDSSimpleException_Throw(uint code, uint index);
	// !DECL 0x00434c20 END
};
STATIC_ASSERT(sizeof(CDSSimpleException) == 0x3c);

#endif
