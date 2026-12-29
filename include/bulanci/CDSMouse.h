#ifndef _C_D_S_MOUSE
#define _C_D_S_MOUSE

#include "IDSInterface.h"

// src: RTTI The IDSReferenced base follows the primary mouse interface.
class CDSMouse : public CDSObject::VirtualBase, public IDSReferenced {
public:
	virtual CDSObject* GetOwner();
	virtual void ReleaseObject();
	// !DECL 0x00423b10 BEGIN
	/* 423B10 */ virtual char** GetObjectClassTable();
	// !DECL 0x00423b10 END
	// !DECL 0x00423b20 BEGIN
	// Compiler-generated deleting destructor for IDSReferenced.
	// !DECL 0x00423b20 END
	// src: REASONED The default mouse has four no-op callbacks at 0x48355c.
	virtual void Activate() {}
	virtual void Deactivate() {}
	virtual void Draw() {}
	virtual void Erase() {}

	// !DECL 0x0042aa30 BEGIN
	/* 42AA30 */ static CDSMouse* CreateObject();
	// !DECL 0x0042aa30 END
};
STATIC_ASSERT(sizeof(CDSMouse) == 0x0c);

#endif
