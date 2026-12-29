#include "CChatList.h"
#include "CListBoxItem.h"


// !FUNC 0x00405ea0 BEGIN
/* 405EA0-405FB2 00112 */
void CChatList::RecalculateHorizontalExtent() {
    int width = (bounds.right - bounds.left) * 3 / 4;
    int remaining = Count();
    style.flags |= 0x10;
    while (remaining) {
        --remaining;
        RECT area = {0, 0, 0, 0};
        CListBoxItem* item = static_cast<CListBoxItem*>(items.entries[remaining]);
        Font()->LayOutAndRender(CStaticText::DisplayText(item->GetItemText()), &area, 0, &style.flags);
        if (area.right - area.left > width)
            width = area.right - area.left;
    }
    style.flags &= ~0x10;
    width += 4;
    if (width != GetItemWidth()) {
        SetItemSize(width, 15);
        UpdateScrollbars(bounds);
    }
}
// !FUNC 0x00405ea0 END

// !FUNC 0x0040d010 BEGIN
/* 40D010-40D089 00079 */
CChatList::CChatList(const ViewRect& area, int itemWidth, CGame* owner)
    : CListBox(area, itemWidth, NoSelection), game(owner) {
    EnableEvents(0x200);
}
// !FUNC 0x0040d010 END

// !FUNC 0x0040d090 BEGIN
/* 40D090-40D096 00006 */
char** CChatList::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3668);
}
// !FUNC 0x0040d090 END

// !FUNC 0x0040d0b0 BEGIN
/* 40D0B0-40D35B 002AB */
uchar CChatList::CChatList_OnEvent(short param_1, int param_2, uint* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0040d0b0 END

// !FUNC 0x0040ff20 BEGIN
/* 40FF20-40FFC3 000A3 */
CChatList* CChatList::Allocate() {
    return new CChatList;
}
// !FUNC 0x0040ff20 END

