#ifndef _C_CHAT_LIST
#define _C_CHAT_LIST

#include "CListBox.h"

class CChatList : public CListBox::CListBox {
    CGame* game;
    CChatList() {}
public:
	// !DECL 0x00405b10 BEGIN
	/* 405B10 */ uchar CChatList_SetHorizontalExtent(uint param_1, uint param_2);
	// !DECL 0x00405b10 END
	// !DECL 0x00405ea0 BEGIN
	/* 405EA0 */ uchar RecalculateHorizontalExtent(CScroller* param_1);
	// !DECL 0x00405ea0 END
	// !DECL 0x0040d010 BEGIN
	/* 40D010 */ CChatList(const ViewRect& area, int itemWidth, CGame* owner);
	// !DECL 0x0040d010 END
	// !DECL 0x0040d090 BEGIN
	/* 40D090 */ virtual char** GetObjectClassTable();
	// !DECL 0x0040d090 END
	// !DECL 0x0040d0b0 BEGIN
	/* 40D0B0 */ uchar CChatList_OnEvent(short param_1, int param_2, uint* param_3);
	// !DECL 0x0040d0b0 END
	// !DECL 0x0040ff20 BEGIN
	/* 40FF20 */ static CChatList* Allocate();
	// !DECL 0x0040ff20 END
};
STATIC_ASSERT(sizeof(CChatList) == 0xe8);

#endif
