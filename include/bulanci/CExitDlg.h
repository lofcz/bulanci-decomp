#ifndef _C_EXIT_DLG
#define _C_EXIT_DLG

#include "CWindow.h"

class CAnim;

class CExitDlg : public CWindow {
    CAnim* animation;
    uint field74;
    uint field78;

public:
    // !DECL 0x004120f0 BEGIN
    static void* CreateObject();
    // !DECL 0x004120f0 END
	// !DECL 0x0040b290 BEGIN
	/* 40B290 */ virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
	// !DECL 0x0040b290 END
	// !DECL 0x00411b50 BEGIN
	/* 411B50 */ CExitDlg();
	// !DECL 0x00411b50 END
	// !DECL 0x00411de0 BEGIN
	/* 411DE0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00411de0 END
};
STATIC_ASSERT(sizeof(CExitDlg) == 0x7c);

#endif
