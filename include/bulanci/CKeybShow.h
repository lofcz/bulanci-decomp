#ifndef _C_KEYB_SHOW
#define _C_KEYB_SHOW

#include "CWindow.h"
#include "CDsString.h"

class CKeybShow : public CWindow {
    // !DECL 0x004224a0 BEGIN
    static CDsString BindingLabel(uchar code);
    // !DECL 0x004224a0 END
public:
    CKeybShow() {}
    // !DECL 0x0040f7d0 BEGIN
    explicit CKeybShow(uchar* bindings);
    // !DECL 0x0040f7d0 END
	// !DECL 0x0040bbf0 BEGIN
	/* 40BBF0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040bbf0 END
	// !DECL 0x0040edb0 BEGIN
	/* 40EDB0 */ static void* CreateObject();
	// !DECL 0x0040edb0 END
};
STATIC_ASSERT(sizeof(CKeybShow) == 0x70);

#endif
