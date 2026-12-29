#ifndef _C_CHAT_EDIT
#define _C_CHAT_EDIT

#include <globals.h>

#include "CEdit.h"
class CChatEdit : public CEdit {
    CColorSwitch* colorSwitch;
    CChatList* transcript;
    CGame* game;
public:
	// !DECL 0x0040b9f0 BEGIN
	/* 40B9F0 */ uchar* CChatEdit_GetTypeDescriptor();
	// !DECL 0x0040b9f0 END
	// !DECL 0x0040ce50 BEGIN
	/* 40CE50 */ void* CChatEdit_BuildAt(uint* param_1, uchar* param_2, uchar* param_3, uchar* param_4);
	// !DECL 0x0040ce50 END
	// !DECL 0x0040cee0 BEGIN
	/* 40CEE0 */ char CChatEdit_OnChar(uchar* param_1, uchar* param_2);
	// !DECL 0x0040cee0 END
	// !DECL 0x0040eca0 BEGIN
	/* 40ECA0 */ static CChatEdit* Allocate();
	// !DECL 0x0040eca0 END
};

STATIC_ASSERT(sizeof(CChatEdit) == 0xc4);
#endif
