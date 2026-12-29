#ifndef _C_SESSION_LIST
#define _C_SESSION_LIST

#include "CWindow.h"
#include "CDsString.h"
#include "CDSDirectPlay.h"
#include <Guiddef.h>

class CListViewer;

class CSessionList : public CWindow {
	CListViewer* listBox;
	CStaticText* statusText;
	CDSView* defaultButton;

public:
	CListViewer* GetListBox() const { return listBox; }
	// !DECL 0x0040a840 BEGIN
	/* 40A840 */ void ClearSessions();
	// !DECL 0x0040a840 END
	// !DECL 0x0040adc0 BEGIN
	/* 40ADC0 */ virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort event, uint sender, uint data);
	// !DECL 0x0040adc0 END
	// !DECL 0x0040c2d0 BEGIN
	/* 40C2D0 */ CSessionList();
	// !DECL 0x0040c2d0 END
	// !DECL 0x0040c530 BEGIN
	/* 40C530 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040c530 END

	// !DECL 0x0040c550 BEGIN
	/* 40C550 */ CSessionItem* CSessionList_GetPick();
	// !DECL 0x0040c550 END
	// !DECL 0x0040c570 BEGIN
	/* 40C570 */ void CSessionList_SelectBySessionGuid(const GUID& guid);
	// !DECL 0x0040c570 END
	// !DECL 0x0040c5d0 BEGIN
	/* 40C5D0 */ void SetStatus(CDsString text);
	// !DECL 0x0040c5d0 END
	// !DECL 0x0040e980 BEGIN
	/* 40E980 */ static void* __cdecl CreateObject();
	// !DECL 0x0040e980 END
	// !DECL 0x0040f380 BEGIN
	/* 40F380 */ static void __cdecl AppendEnumSession(const CDSDirectPlay::Session* session, void* context);
	// !DECL 0x0040f380 END
};
STATIC_ASSERT(sizeof(CSessionList) == 0x7c);

#endif
