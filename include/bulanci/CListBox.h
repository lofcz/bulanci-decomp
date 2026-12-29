#ifndef _C_LIST_BOX
#define _C_LIST_BOX

#include "CListViewer.h"
#include "ViewRect.h"
#include "CStaticText.h"

namespace CListBox {

class CListBox : public CListViewer {
protected:
    CDSFont* font;
    CStaticText::TextStyle style;
    CListBox() : font(0) {}
public:
    /* 408CC0 */ CListBox(ViewRect bounds, int itemWidth, uint layoutFlags);
	// !DECL 0x00405fc0 BEGIN
	/* 405FC0 */ uchar CListBox_RenderItem(int* param_1, int param_2);
	// !DECL 0x00405fc0 END
	// !DECL 0x00408200 BEGIN
	/* 408200 */ ~CListBox();
	// !DECL 0x00408200 END
	// !DECL 0x00408290 BEGIN
	/* 408290 */ virtual char** GetObjectClassTable();
	// !DECL 0x00408290 END
	// !DECL 0x00408350 BEGIN
	/* 408350 */ void* CListBox_vDtor(uint flags);
	// !DECL 0x00408350 END
	// !DECL 0x00408df0 BEGIN
	/* 408DF0 */ static CListBox* Create();
	// !DECL 0x00408df0 END
};

STATIC_ASSERT(sizeof(CListBox) == 0xe4);
} // namespace CListBox

#endif
