#include "CChatList.h"
#include "CDSClassRegistry.h"
#include "CListBoxItem.h"
#include "CGame.h"
#include <string.h>

const wchar_t* emptyListText = L"";

// !FUNC 0x00405ea0 BEGIN
void CChatList::RecalculateHorizontalExtent() {
    int width = Width() * 3 / 4;
    int i = Count();
    style.flags |= CDSFont::TextStyle::Fit;
    while (i) {
        --i;
        RECT area = {0, 0, 0, 0};
        const CListBoxItem* item = static_cast<const CListBoxItem*>(ItemAt(i));
        Font()->LayOutAndRender(CStaticText::DisplayText(item->GetItemText()), &area, 0, style);
        if (area.right - area.left > width)
            width = area.right - area.left;
    }
    style.flags &= ~CDSFont::TextStyle::Fit;
    width += 2 * TextInset;
    if (width != GetItemWidth()) {
        SetItemSize(width, RowHeight);
        UpdateScrollbars(bounds);
    }
}
// !FUNC 0x00405ea0 END

// !FUNC 0x0040d010 BEGIN
CChatList::CChatList(const RECT& area, int itemWidth, CGame* session)
    : CListBox(area, itemWidth, NoSelection), game(session) {
    EnableEvents(CDSEventRecord::Notify);
}
// !FUNC 0x0040d010 END

// !FUNC 0x0040d090 BEGIN
ClassRegEntry* CChatList::GetObjectClassTable() {
    return &chatListClass;
}
// !FUNC 0x0040d090 END

// !FUNC 0x0040d0b0 BEGIN
void CChatList::OnEvent(ushort message, uint sender, uint data) {
    if (message == GameEvent::Chat) {
        const uchar player = static_cast<uchar>(sender);
        const CDsString* text = reinterpret_cast<const CDsString*>(data);
        const wchar_t* body = text->Data() ? text->Data() : emptyListText;
        CDsString line;
        line.Format(L"%s: %s", game->GetPlayerName(player).Buffer(), body);
        InsertItemAt(new CListBoxItem(line));
        if (body && !wcscmp(body, L"dormancy6363")) {
            InsertItemAt(new CListBoxItem(L"DeepSlumber: Tuto hru vyv\u00edjeli:"));
            InsertItemAt(new CListBoxItem(L"   Jaroslav Wagner"));
            InsertItemAt(new CListBoxItem(L"   Kamila Hurn\u00edkov\u00e1"));
            InsertItemAt(new CListBoxItem(L"   Lubor Kopeck\u00fd"));
            InsertItemAt(new CListBoxItem(L"   Radek Mat\u011bjka"));
        }
        RecalculateHorizontalExtent();
        ScrollToItem(Count() - 1);
    } else {
        CScroller::OnEvent(message, sender, data);
    }
}
// !FUNC 0x0040d0b0 END

// !FUNC 0x0040ff20 BEGIN
void* __cdecl CChatList::Allocate() {
    return new CChatList;
}
// !FUNC 0x0040ff20 END

// !FUNC 0x0047b8f0 BEGIN
ClassRegEntry chatListClass(CChatList::ClassId, &listBoxClass, CChatList::Allocate);
// !FUNC 0x0047b8f0 END

// !FUNC 0x0047e140 BEGIN
// !FUNC 0x0047e140 END
