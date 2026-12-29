#ifndef _C_HELP_VIEW
#define _C_HELP_VIEW

#include "CDSView.h"

class CHelpView : public CDSView {
public:
	// !DECL 0x004215b0 BEGIN
	/* 4215B0 */ virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
	// !DECL 0x004215b0 END
	// !DECL 0x004218a0 BEGIN
	/* 4218A0 */ CHelpView();
	// !DECL 0x004218a0 END
	// !DECL 0x00421900 BEGIN
	/* 421900 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00421900 END
	// !DECL 0x00421910 BEGIN
	// VC8 destructor adjustment for IDSUserData.
	// !DECL 0x00421910 END
	// !DECL 0x00421ba0 BEGIN
	/* 421BA0 */ static void* __cdecl CreateObject();
	// !DECL 0x00421ba0 END
};
STATIC_ASSERT(sizeof(CHelpView) == 0x68);

#endif
