#pragma once

#include "CListViewer.h"
#include "CDSFont.h"
#include "ViewRect.h"
#include "CStaticText.h"

class CListBox : public CListViewer {
protected:
    enum { RowHeight = 15, TextInset = 2 };
    CStaticText::FontReference font;
    CDSFont* Font() const { return font; }
    CStaticText::TextStyle style;
    CListBox() {}
public:
    enum { ClassId = 0x7df };
    static ClassRegEntry classInfo;
    static const wchar_t* emptyText;

    CListBox(ViewRect bounds, int itemWidth, uint layoutFlags);
    virtual void RenderItem(const RECT& bounds, const CItemInfo* entry);
    virtual ~CListBox();
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();
};

STATIC_ASSERT(sizeof(CListBox) == 0xe4);
