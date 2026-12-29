#include "CChatList.h"
#include "CDSClassRegistry.h"
#include "CListBoxItem.h"
#include "CGame.h"
#include <string.h>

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
CChatList::CChatList(const RECT& area, int itemWidth, CGame* owner)
    : CListBox(area, itemWidth, NoSelection), game(owner) {
    EnableEvents(0x200);
}
// !FUNC 0x0040d010 END

// !FUNC 0x0040d090 BEGIN
/* 40D090-40D096 00006 */
ClassRegEntry* CChatList::GetObjectClassTable() {
    return &DAT_004b3668;
}
// !FUNC 0x0040d090 END

// !FUNC 0x0040d0b0 BEGIN
/* 40D0B0-40D35B 002AB */
void CChatList::OnEvent(ushort message, uint sender, uint data) {
    if (message == 0xe1) {
        const CDsString* text = reinterpret_cast<const CDsString*>(data);
        const wchar_t* body = text->Data() ? text->Data() : *reinterpret_cast<const wchar_t* const*>(&PTR_DAT_004ae7a8);
        CDsString line;
        line.Format(L"%s: %s", game->GetPlayerName(static_cast<uchar>(sender)).Buffer(), body);
        InsertItemAt(new CListBoxItem(line), -1);
        if (body && !wcscmp(body, L"dormancy6363")) {
            InsertItemAt(new CListBoxItem(L"DeepSlumber: Tuto hru vyv\u00edjeli:"), -1);
            InsertItemAt(new CListBoxItem(L"   Jaroslav Wagner"), -1);
            InsertItemAt(new CListBoxItem(L"   Kamila Hurn\u00edkov\u00e1"), -1);
            InsertItemAt(new CListBoxItem(L"   Lubor Kopeck\u00fd"), -1);
            InsertItemAt(new CListBoxItem(L"   Radek Mat\u011bjka"), -1);
        }
        RecalculateHorizontalExtent();
        ScrollToItem(Count() - 1);
    } else {
        CScroller::OnEvent(message, sender, data);
    }
}
// !FUNC 0x0040d0b0 END

// !FUNC 0x0040ff20 BEGIN
/* 40FF20-40FFC3 000A3 */
void* __cdecl CChatList::Allocate() {
    return new CChatList;
}
// !FUNC 0x0040ff20 END

// !FUNC 0x0047b8f0 BEGIN
ClassRegEntry DAT_004b3668(0x807, &DAT_004b33e0, CChatList::Allocate);
// !FUNC 0x0047b8f0 END

// !FUNC 0x0047e140 BEGIN
// Compiler-generated cleanup for DAT_004b3668.
// !FUNC 0x0047e140 END
