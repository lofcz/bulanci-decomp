#ifndef _C_D_S_REG_KEY_EXCEPTION
#define _C_D_S_REG_KEY_EXCEPTION

#include "CDSException.h"
#include "CDsString.h"

class CDSRegKeyException : public CDSException {
    static const Vtable classVtable;
	uint status;
	CDsString key;
	CDsString formatted;
    CDSRegKeyException() : CDSException(classVtable), status(0) {}
public:
	// !DECL 0x00437b20 BEGIN
	/* 437B20 */ uchar* CDSRegKeyException_GetClassTable();
	// !DECL 0x00437b20 END
	// !DECL 0x00437b30 BEGIN
	/* 437B30 */ ~CDSRegKeyException();
	// !DECL 0x00437b30 END
	// !DECL 0x00437ba0 BEGIN
	/* 437BA0 */ CDSRegKeyException(uint error, CDsString path);
	// !DECL 0x00437ba0 END
	// !DECL 0x00437c40 BEGIN
	/* 437C40 */ wchar_t* CDSRegKeyException_What(const wchar_t* format);
	// !DECL 0x00437c40 END
	// !DECL 0x00437cd0 BEGIN
	/* 437CD0 */ static __declspec(noreturn) void __stdcall ThrowFromWin32(uint status, CDsString path);
	// !DECL 0x00437cd0 END
	// !DECL 0x004380c0 BEGIN
	/* 4380C0 */ static void* __cdecl CreateObject();
	// !DECL 0x004380c0 END
	// !DECL 0x00438140 BEGIN
	/* 438140 */ void* CDSRegKeyException_DtorScalar(uint flags);
	// !DECL 0x00438140 END
};

STATIC_ASSERT(sizeof(CDSRegKeyException) == 0x48);

#endif
