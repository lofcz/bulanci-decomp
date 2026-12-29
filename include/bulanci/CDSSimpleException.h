#ifndef _C_D_S_SIMPLE_EXCEPTION
#define _C_D_S_SIMPLE_EXCEPTION

#include "CDSException.h"

class CDSSimpleException : public CDSException {
    static const Vtable classVtable;
    CDSSimpleException() throw() : CDSException(classVtable) {}
    CDSSimpleException(uint code, uint index) throw() : CDSException(classVtable, code, index, 1) {}
public:
    // !DECL 0x00434da0 BEGIN
    /* 434DA0 */ static void* CreateObject();
    // !DECL 0x00434da0 END
	// !DECL 0x00434ac0 BEGIN
	/* 434AC0 */ uchar* CDSSimpleException_GetClassTable();
	// !DECL 0x00434ac0 END
	// !DECL 0x00434ad0 BEGIN
	/* 434AD0 */ const wchar_t* CDSSimpleException_What(const wchar_t* message);
	// !DECL 0x00434ad0 END
	// !DECL 0x00434c20 BEGIN
	/* 434C20 */ static void CDSSimpleException_Throw(uint code, uint index);
	// !DECL 0x00434c20 END
};
STATIC_ASSERT(sizeof(CDSSimpleException) == 0x3c);

#endif
