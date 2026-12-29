#ifndef _C_SESSION_LIST
#define _C_SESSION_LIST

#include <globals.h>

class CSessionList {
	struct SessionListBox {
		uchar prefix[0xbc];
		CSessionItem** selected;
		int capacity;
		int count;
	};
	uchar prefix[0x70];
	SessionListBox* listBox;
	CStaticText* statusText;
	CButton* defaultButton;

public:
	// !DECL 0x0040adc0 BEGIN
	/* 40ADC0 */ uchar CSessionList_OnEvent(short param_1, uint param_2, uint param_3);
	// !DECL 0x0040adc0 END
	// !DECL 0x0040c2d0 BEGIN
	/* 40C2D0 */ void* CSessionList_BuildDialog(void* param_1);
	// !DECL 0x0040c2d0 END
	// !DECL 0x0040c530 BEGIN
	/* 40C530 */ uchar* CSessionList_GetTypeDescriptor();
	// !DECL 0x0040c530 END

	// !DECL 0x0040c550 BEGIN
	/* 40C550 */ CSessionItem* CSessionList_GetPick();
	// !DECL 0x0040c550 END
	// !DECL 0x0040c570 BEGIN
	/* 40C570 */ void CSessionList_SelectBySessionGuid(uchar* param_1);
	// !DECL 0x0040c570 END
	// !DECL 0x0040c5d0 BEGIN
	/* 40C5D0 */ void CSessionList_SetStatusFromStringHandle(int param_1);
	// !DECL 0x0040c5d0 END
};
STATIC_ASSERT(sizeof(CSessionList) == 0x7c);

#endif
