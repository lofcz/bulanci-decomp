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
	/* 406750 */ virtual char** GetObjectClassTable();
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
	// !DECL 0x00448ed6 BEGIN
	/* 448ED6 */ static int CNumEdit_ParseWideDigits(wchar_t* text);
	// !DECL 0x00448ed6 END
	// !DECL 0x0044eb1e BEGIN
	/* 44EB1E */ static ulong wcstoxl(localeinfo_struct* param_1, wchar_t* param_2, wchar_t** param_3, int param_4, int param_5);
	// !DECL 0x0044eb1e END
	// !DECL 0x0044ed15 BEGIN
	/* 44ED15 */ static long _wcstol(wchar_t* param_1, wchar_t** param_2, int param_3);
	// !DECL 0x0044ed15 END
	// !DECL 0x0044ed3e BEGIN
	/* 44ED3E */ static int _iswctype_l(int param_1, int param_2, int param_3);
	// !DECL 0x0044ed3e END
	// !DECL 0x00451606 BEGIN
	/* 451606 */ static int _wchartodigit(ushort param_1);
	// !DECL 0x00451606 END
	// !DECL 0x004522a9 BEGIN
	/* 4522A9 */ static int _crtGetStringTypeW_stat(localeinfo_struct* param_1, ulong param_2, wchar_t* param_3, int param_4, ushort* param_5, int param_6, int param_7);
	// !DECL 0x004522a9 END
	// !DECL 0x004524cd BEGIN
	/* 4524CD */ static uchar _crtGetStringTypeW(localeinfo_struct* param_1, ulong param_2, wchar_t* param_3, int param_4, ushort* param_5, int param_6, int param_7);
	// !DECL 0x004524cd END
};
STATIC_ASSERT(sizeof(CNumEdit) == 0xc4);

#endif
