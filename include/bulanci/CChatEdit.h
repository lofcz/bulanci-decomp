#ifndef _C_CHAT_EDIT
#define _C_CHAT_EDIT

#include <globals.h>

#include "CControls.h"

class CChatList;

class CChatEdit : public CEdit {
    CColorSwitch* colorSwitch;
    CChatList* transcript;
    CGame* game;
    CChatEdit();

public:
	// !DECL 0x0040b9f0 BEGIN
	/* 40B9F0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040b9f0 END
	// !DECL 0x0040ce50 BEGIN
	CChatEdit(const RECT& rect, CColorSwitch* selector, CChatList* list, CGame* session);
	// !DECL 0x0040ce50 END
	// !DECL 0x0040cee0 BEGIN
	/* 40CEE0 */ bool CDSView_OnKeyDown(uchar key, bool repeat);
	// !DECL 0x0040cee0 END
	// !DECL 0x0040eca0 BEGIN
	/* 40ECA0 */ static void* __cdecl Allocate();
	// !DECL 0x0040eca0 END
};

STATIC_ASSERT(sizeof(CChatEdit) == 0xc4);
#endif
