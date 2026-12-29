#ifndef _C_MSG_DIALOG
#define _C_MSG_DIALOG

#include "CWindow.h"
#include "CDsString.h"

class CMsgDialog : public CWindow {
public:
	CMsgDialog() {}
    // !DECL 0x0040f2c0 BEGIN
    static ushort ShowModal(CDsString text);
    // !DECL 0x0040f2c0 END

	// !DECL 0x0040b760 BEGIN
	/* 40B760 */ virtual char** GetObjectClassTable();
	// !DECL 0x0040b760 END
	// !DECL 0x0040be80 BEGIN
	/* 40BE80 */ CMsgDialog(CDsString message, uint choice);
	// !DECL 0x0040be80 END
	// !DECL 0x0040e780 BEGIN
	/* 40E780 */ static CMsgDialog* CMsgDialog_Allocate();
	// !DECL 0x0040e780 END
};

STATIC_ASSERT(sizeof(CMsgDialog) == 0x70);

#endif
