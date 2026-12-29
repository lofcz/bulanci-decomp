#ifndef _C_PAUSE_DLG
#define _C_PAUSE_DLG

#include "CWindow.h"

class CPauseDlg : public CWindow {
    CGame* game;
    CButton* pauseButton;
    CButton* resumeButton;

    CPauseDlg() {
        extern const Vtable pauseDialogVtable;
        extern const void* const pauseDialogStreamable[];
        extern const EventVtable pauseDialogEvents;
        extern const void* const pauseDialogUserData[];
        objectVtable = &pauseDialogVtable;
        streamableVtable = pauseDialogStreamable;
        eventVtable = &pauseDialogEvents;
        userDataVtable = pauseDialogUserData;
    }

public:
	// !DECL 0x0040ac20 BEGIN
	/* 40AC20 */ uchar OnKeyDown(char key, char repeat);
	// !DECL 0x0040ac20 END
	// !DECL 0x0040b2f0 BEGIN
	/* 40B2F0 */ uchar CPauseDlg_OnNotify(short param_1, uchar param_2, int param_3);
	// !DECL 0x0040b2f0 END
	// !DECL 0x0040b410 BEGIN
	/* 40B410 */ void CPauseDlg_OnCommand(ushort param_1);
	// !DECL 0x0040b410 END
	// !DECL 0x0040be10 BEGIN
	/* 40BE10 */ ClassRegEntry* CPauseDlg_GetClassTable();
	// !DECL 0x0040be10 END
	// !DECL 0x0040f090 BEGIN
	/* 40F090 */ static CPauseDlg* Allocate();
	// !DECL 0x0040f090 END

	// !DECL 0x00411df0 BEGIN
	/* 411DF0 */ void* CPauseDlg_Build(CGame* param_1);
	// !DECL 0x00411df0 END
};

#endif
