#ifndef _C_PAUSE_DLG
#define _C_PAUSE_DLG

#include "CWindow.h"

class CPauseDlg : public CWindow {
    CGame* game;
    CButton* pauseButton;
    CButton* resumeButton;

    // !DECL 0x0040ac50 BEGIN
    void ShowSetup();
    // !DECL 0x0040ac50 END

public:
    CPauseDlg() {}

	// !DECL 0x0040ac20 BEGIN
	/* 40AC20 */ virtual bool CDSView_OnKeyDown(uchar key, bool repeat);
	// !DECL 0x0040ac20 END
	// !DECL 0x0040b2f0 BEGIN
	/* 40B2F0 */ virtual void OnEvent(ushort message, uint slot, uint paused);
	// !DECL 0x0040b2f0 END
	// !DECL 0x0040b410 BEGIN
	/* 40B410 */ virtual void CDSApp_RouteSyntheticCloseEvent(ushort command, uint first, uint second);
	// !DECL 0x0040b410 END
	// !DECL 0x0040be10 BEGIN
	/* 40BE10 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040be10 END
	// !DECL 0x0040f090 BEGIN
	/* 40F090 */ static void* CreateObject();
	// !DECL 0x0040f090 END

	// !DECL 0x00411df0 BEGIN
	/* 411DF0 */ explicit CPauseDlg(CGame* currentGame);
	// !DECL 0x00411df0 END
};

#endif
