#ifndef _C_NUM_EDIT
#define _C_NUM_EDIT

#include "CEdit.h"

class CNumEdit : public CEdit {
    int minimum;
    int maximum;
    int value;

public:
    CNumEdit() {}
    // !DECL 0x00407d50 BEGIN
    /* 407D50 */ CNumEdit(ViewRect rect, int maxLength, int minimum, int maximum, uint charSpacing);
    // !DECL 0x00407d50 END
	// !DECL 0x004031a0 BEGIN
	/* 4031A0 */ virtual void SaveViewData(void* data);
	// !DECL 0x004031a0 END
	// !DECL 0x00404550 BEGIN
	/* 404550 */ virtual bool CanLoseFocus(int reason);
	// !DECL 0x00404550 END
	// !DECL 0x00406290 BEGIN
	/* 406290 */ virtual bool AcceptText(CDsString text);
	// !DECL 0x00406290 END
	// !DECL 0x00406750 BEGIN
	/* 406750 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00406750 END
	// !DECL 0x00407220 BEGIN
	/* 407220 */ void CNumEdit_SetValue(int number);
	// !DECL 0x00407220 END
	// !DECL 0x004073e0 BEGIN
	/* 4073E0 */ static void* __cdecl CreateObject();
	// !DECL 0x004073e0 END
	// !DECL 0x00407de0 BEGIN
	/* 407DE0 */ virtual bool CDSView_OnChar(uchar character);
	// !DECL 0x00407de0 END
	// !DECL 0x00407e00 BEGIN
	/* 407E00 */ virtual void LoadViewData(const void* data);
	// !DECL 0x00407e00 END
};
STATIC_ASSERT(sizeof(CNumEdit) == 0xc4);

#endif
