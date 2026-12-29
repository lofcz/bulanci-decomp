#ifndef _C_HISTORY_VIEW
#define _C_HISTORY_VIEW

#include "CDSView.h"

class CHistoryView : public CDSView {
public:
	// !DECL 0x00422f00 BEGIN
	static CHistoryView* CreateObject();
	// !DECL 0x00422f00 END
	// !DECL 0x00422670 BEGIN
	/* 422670 */ virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second);
	// !DECL 0x00422670 END
	// !DECL 0x00422a70 BEGIN
	/* 422A70 */ CHistoryView();
	// !DECL 0x00422a70 END
	// !DECL 0x00422ad0 BEGIN
	/* 422AD0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00422ad0 END
};

#endif
