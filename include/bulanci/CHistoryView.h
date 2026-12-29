#ifndef _C_HISTORY_VIEW
#define _C_HISTORY_VIEW

#include "CDSView.h"

class CHistoryView : public CDSView {
public:
	// !DECL 0x00422670 BEGIN
	/* 422670 */ void CHistoryView_OnEvent(ushort message, uint first, uint second);
	// !DECL 0x00422670 END
	// !DECL 0x00422a70 BEGIN
	/* 422A70 */ void* CHistoryView_ctor(void* param_1);
	// !DECL 0x00422a70 END
	// !DECL 0x00422ad0 BEGIN
	/* 422AD0 */ uchar* CHistoryView_GetClassTable();
	// !DECL 0x00422ad0 END
};

#endif
