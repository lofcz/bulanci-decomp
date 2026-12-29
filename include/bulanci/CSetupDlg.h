#ifndef _C_SETUP_DLG
#define _C_SETUP_DLG

#include "CWindow.h"
#include "CScrollBar.h"

class CSetupDlg : public CWindow {
    CScrollBar* volumeBar;
    CStaticText* volumeLabel;

public:
	int GetVolumeBinding() const { return volumeBar->Value(); }

	// !DECL 0x0040e290 BEGIN
	/* 40E290 */ CSetupDlg();
	// !DECL 0x0040e290 END
	// !DECL 0x0040e4d0 BEGIN
	/* 40E4D0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040e4d0 END
	// !DECL 0x0040e4e0 BEGIN
	/* 40E4E0 */ void UpdateVolumeLabel(int volume);
	// !DECL 0x0040e4e0 END
	// !DECL 0x0040e5b0 BEGIN
	/* 40E5B0 */ virtual void OnEvent(ushort message, uint first, uint second);
	// !DECL 0x0040e5b0 END

	// !DECL 0x0040e590 BEGIN
	/* 40E590 */ void SetVolumeBinding(int volume);
	// !DECL 0x0040e590 END
	// !DECL 0x0040f1e0 BEGIN
	/* 40F1E0 */ static void* __cdecl CreateObject();
	// !DECL 0x0040f1e0 END
};
STATIC_ASSERT(sizeof(CSetupDlg) == 0x78);

#endif
