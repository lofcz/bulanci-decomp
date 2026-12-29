#ifndef _C_D_S_RESOURCE_EXCEPTION
#define _C_D_S_RESOURCE_EXCEPTION

#include "CDSException.h"
#include "CDsString.h"

class CDSResourceException : public CDSException {
    static const Vtable classVtable;
    uint resourceId;
    CDsString message;

public:
	// !DECL 0x004346f0 BEGIN
	/* 4346F0 */ static void ThrowMissingResource(uint key);
	// !DECL 0x004346f0 END
	// !DECL 0x00434350 BEGIN
	/* 434350 */ wchar_t* CDSResourceException_What(const wchar_t* format);
	// !DECL 0x00434350 END
	// !DECL 0x00434430 BEGIN
	/* 434430 */ uchar* CDSResourceException_GetClassTable();
	// !DECL 0x00434430 END
	// !DECL 0x00434440 BEGIN
	/* 434440 */ ~CDSResourceException();
	// !DECL 0x00434440 END
	// !DECL 0x004344a0 BEGIN
	/* 4344A0 */ CDSResourceException();
	// !DECL 0x004344a0 END
	// !DECL 0x004344d0 BEGIN
	/* 4344D0 */ static void* CreateObject();
	// !DECL 0x004344d0 END
	// !DECL 0x004348e0 BEGIN
	/* 4348E0 */ void* CDSResourceException_DtorScalar(uint flags);
	// !DECL 0x004348e0 END

	// !DECL 0x00434400 BEGIN
	/* 434400 */ explicit CDSResourceException(uint resource);
	// !DECL 0x00434400 END
};

STATIC_ASSERT(sizeof(CDSResourceException) == 0x44);
#endif
