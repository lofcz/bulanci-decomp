#ifndef _C_SESSION_LIST
#define _C_SESSION_LIST

#include "CDSView.h"

class CSessionList : public CDSView {
	uchar dialogState[8];
	CListViewer* listBox;
	CStaticText* statusText;
	CDSView* defaultButton;

public:
	// !DECL 0x0040adc0 BEGIN
	/* 40ADC0 */ virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort event, uint sender, uint data);
	// !DECL 0x0040adc0 END
	// !DECL 0x0040c2d0 BEGIN
	/* 40C2D0 */ void* CSessionList_BuildDialog(void*);
	// !DECL 0x0040c2d0 END
	// !DECL 0x0040c530 BEGIN
	/* 40C530 */ virtual char** GetObjectClassTable();
	// !DECL 0x0040c530 END

	// !DECL 0x0040c550 BEGIN
	/* 40C550 */ CSessionItem* CSessionList_GetPick();
	// !DECL 0x0040c550 END
	// !DECL 0x0040c570 BEGIN
	/* 40C570 */ void CSessionList_SelectBySessionGuid(uchar* guid);
	// !DECL 0x0040c570 END
	// !DECL 0x0040c5d0 BEGIN
	/* 40C5D0 */ void CSessionList_SetStatusFromStringHandle(int stringHandle);
	// !DECL 0x0040c5d0 END
};
STATIC_ASSERT(sizeof(CSessionList) == 0x7c);

#endif
