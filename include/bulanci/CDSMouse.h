#ifndef _C_D_S_MOUSE
#define _C_D_S_MOUSE

#include "IDSInterface.h"

// src: RTTI The IDSReferenced base follows the primary mouse interface.
class CDSMouse : public CDSObject::VirtualBase, public IDSReferenced {
public:
	// !DECL 0x00423b10 BEGIN
	/* 423B10 */ virtual char** GetObjectClassTable();
	// !DECL 0x00423b10 END
	// !DECL 0x00423b20 BEGIN
	/* 423B20 */ uchar CDSMouse_ScalarDeletingDtor_thunk(uchar flags);
	// !DECL 0x00423b20 END
};
STATIC_ASSERT(sizeof(CDSMouse) == 0x0c);

#endif
