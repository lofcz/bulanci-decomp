#ifndef _C_LEVEL_LIST
#define _C_LEVEL_LIST

#include "CListBox.h"

class CLevelList : public CListBox::CListBox {
public:
	// !DECL 0x0040b0c0 BEGIN
	/* 40B0C0 */ CLevelList();
	// !DECL 0x0040b0c0 END
	// !DECL 0x0040b120 BEGIN
	/* 40B120 */ virtual char** GetObjectClassTable();
	// !DECL 0x0040b120 END
	// !DECL 0x0040d490 BEGIN
	/* 40D490 */ uchar CLevelList_RenderItem(int* param_1, CListBoxItem* param_2);
	// !DECL 0x0040d490 END

	// !DECL 0x0040d3f0 BEGIN
	/* 40D3F0 */ void CStartGame2_SelectPlayerByName(wchar_t* param_1);
	// !DECL 0x0040d3f0 END
};

#endif
