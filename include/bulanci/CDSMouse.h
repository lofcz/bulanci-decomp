#ifndef _C_D_S_MOUSE
#define _C_D_S_MOUSE

#include <globals.h>

class CDSMouse {
	// src: RTTI The IDSReferenced base follows the primary mouse interface.
	const void* referencedVtable;
	int refs;

public:
	// !DECL 0x00423b10 BEGIN
	/* 423B10 */ virtual uchar* CDSMouse_GetClassRegistry();
	// !DECL 0x00423b10 END
	// !DECL 0x00423b20 BEGIN
	/* 423B20 */ uchar CDSMouse_ScalarDeletingDtor_thunk(uchar param_1);
	// !DECL 0x00423b20 END
};
STATIC_ASSERT(sizeof(CDSMouse) == 0x0c);

#endif
