#ifndef _C_KEYB_SHOW
#define _C_KEYB_SHOW

#include "CWindow.h"

class CKeybShow : public CWindow {
public:
	// !DECL 0x0040bbf0 BEGIN
	/* 40BBF0 */ virtual char** GetObjectClassTable();
	// !DECL 0x0040bbf0 END
	// !DECL 0x0040edb0 BEGIN
	/* 40EDB0 */ static CKeybShow* Allocate();
	// !DECL 0x0040edb0 END
};
STATIC_ASSERT(sizeof(CKeybShow) == 0x70);

#endif
