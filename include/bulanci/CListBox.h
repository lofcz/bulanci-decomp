#ifndef _C_LIST_BOX
#define _C_LIST_BOX

#include "CListViewer.h"
#include "CDSFont.h"
#include "ViewRect.h"
#include "CStaticText.h"

extern const wchar_t* emptyListText;

class CListBox : public CListViewer {
protected:
    enum { RowHeight = 15, TextInset = 2 };
    CStaticText::FontReference font;
    CDSFont* Font() const { return font.value; }
    CStaticText::TextStyle style;
    CListBox() {}

public:
    enum { ClassId = 0x7df };

    // !DECL 0x00408cc0 BEGIN
    CListBox(ViewRect bounds, int itemWidth, uint layoutFlags);
    // !DECL 0x00408cc0 END
    // !DECL 0x00405fc0 BEGIN
    virtual void RenderItem(const RECT& bounds, const CItemInfo* entry);
    // !DECL 0x00405fc0 END
    // !DECL 0x00408200 BEGIN
    virtual ~CListBox();
    // !DECL 0x00408200 END
    // !DECL 0x00408290 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00408290 END
    // !DECL 0x004082a0 BEGIN
    // !DECL 0x004082a0 END
    // !DECL 0x004082b0 BEGIN
    // !DECL 0x004082b0 END
    // !DECL 0x0040b130 BEGIN
    // !DECL 0x0040b130 END
    // !DECL 0x0040d0a0 BEGIN
    // !DECL 0x0040d0a0 END
    // !DECL 0x00408350 BEGIN
    // !DECL 0x00408350 END
    // !DECL 0x00408df0 BEGIN
    static void* __cdecl Create();
    // !DECL 0x00408df0 END
};

STATIC_ASSERT(sizeof(CListBox) == 0xe4);

#endif
