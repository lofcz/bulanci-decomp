#ifndef _C_MSG_DIALOG
#define _C_MSG_DIALOG

#include "CWindow.h"

class CMsgDialog : public CWindow {
public:
	CMsgDialog() {
		extern const Vtable CMsgDialog_vftable;
		extern const void* const CMsgDialog_streamable_vftable[];
		extern const EventVtable CMsgDialog_event_vftable;
		extern const void* const CMsgDialog_userdata_vftable[];
		resource = 0;
		objectVtable = &CMsgDialog_vftable;
		streamableVtable = CMsgDialog_streamable_vftable;
		eventVtable = &CMsgDialog_event_vftable;
		userDataVtable = CMsgDialog_userdata_vftable;
	}

	// !DECL 0x0040b760 BEGIN
	/* 40B760 */ ClassRegEntry* CMsgDialog_GetClassTable();
	// !DECL 0x0040b760 END
	// !DECL 0x0040be80 BEGIN
	/* 40BE80 */ void* CMsgDialog_ctor(int param_1, uint* param_2);
	// !DECL 0x0040be80 END
	// !DECL 0x0040e780 BEGIN
	/* 40E780 */ static CMsgDialog* CMsgDialog_Allocate();
	// !DECL 0x0040e780 END
};

STATIC_ASSERT(sizeof(CMsgDialog) == 0x70);

#endif
