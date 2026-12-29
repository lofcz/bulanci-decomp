#ifndef _C_HELP_VIEW
#define _C_HELP_VIEW

#include "CDSView.h"

class CHelpView : public CDSView {
public:
	// !DECL 0x004218a0 BEGIN
	/* 4218A0 */ CHelpView();
	// !DECL 0x004218a0 END
	// !DECL 0x00421900 BEGIN
	/* 421900 */ virtual char** GetObjectClassTable();
	// !DECL 0x00421900 END
	// !DECL 0x00421ba0 BEGIN
	/* 421BA0 */ static void* __cdecl CreateObject();
	// !DECL 0x00421ba0 END
};
STATIC_ASSERT(sizeof(CHelpView) == 0x68);

#endif
