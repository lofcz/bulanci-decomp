#include "CListViewer.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CScrollBar.h"
#include "CDSApp.h"
#include "_Globals.h"
// !PROLOGUE END

// !FUNC 0x00404100 BEGIN
/* 404100-404110 00010 */
int CScroller::GetScrollbarThickness() {
    const RECT& track = horizontal->bounds;
    return track.bottom - track.top;
}
// !FUNC 0x00404100 END

// !FUNC 0x00404180 BEGIN
/* 404180-4041D5 00055 */
void CScroller::GetContentRect(CDSRect* rect) {
    CDSImage::Point origin(screenBounds.left + 3, screenBounds.top + 3);
    rect->SetOrigin(origin);
    CDSImage::Point corner(screenBounds.right - 3, screenBounds.bottom - 3);
    rect->SetCorner(corner.x, corner.y);
    int thickness = GetScrollbarThickness();
    if (horizontal->viewFlags & Visible)
        rect->bottom -= thickness;
    if (vertical->viewFlags & Visible)
        rect->right -= thickness;
}
// !FUNC 0x00404180 END

// !FUNC 0x004041e0 BEGIN
/* 4041E0-404232 00052 */
void CListViewer::CListViewer_GetContentAreaSize(ContentSize* size) {
    int clientHeight = bounds.bottom - bounds.top;
    size->width = bounds.right - bounds.left;
    size->height = clientHeight;
    size->width -= 6;
    size->height -= 6;
    int thickness = GetScrollbarThickness();
    if (horizontal->viewFlags & Visible)
        size->height -= thickness;
    if (vertical->viewFlags & Visible)
        size->width -= thickness;
}
// !FUNC 0x004041e0 END

// !FUNC 0x00404240 BEGIN
/* 404240-404289 00049 */
void CListViewer::GetVisibleRect(CDSRect* rect) {
    ContentSize client;
    CListViewer_GetContentAreaSize(&client);
    rect->SetOrigin(scroll);
    rect->SetSize(CDSImage::Point(client.width, client.height));
}
// !FUNC 0x00404240 END


// !FUNC 0x00404290 BEGIN
/* 404290-404318 00088 */
void CListViewer::CListViewer_IndexToItemRect(int index, RECT* rect) {
    if (layoutFlags & ByColumn) {
        int rows = extent.y / itemSize.y;
        rect->left = index / rows;
        rect->top = index - rect->left * rows;
    } else {
        int columns = extent.x / itemSize.x;
        rect->top = index / columns;
        rect->left = index - rect->top * columns;
    }
    rect->left *= itemSize.x;
    rect->top *= itemSize.y;
    int bottom = rect->top + itemSize.y;
    int right = rect->left + itemSize.x;
    rect->right = right;
    rect->bottom = bottom;
}
// !FUNC 0x00404290 END

// !FUNC 0x00404320 BEGIN
/* 404320-40438A 0006A */
void CListViewer::InvalidateItem(Item* item) {
    ItemRect rect;
    CListViewer_IndexToItemRect(item->index, &rect);
    rect.Offset(3 - scroll.x, 3 - scroll.y);
    Invalidate(&rect, false);
}
// !FUNC 0x00404320 END

// !FUNC 0x00404390 BEGIN
/* 404390-4044E3 00153 */
void CListViewer::UpdateContentSize(const RECT& area) {
    if (!items.size) {
        extent.Set(0, 0);
        return;
    }

    int availableWidth = area.right - area.left;
    int availableHeight = area.bottom - area.top;
    int thickness = GetScrollbarThickness();
    bool clipped = false;
    uint byColumn = layoutFlags & ByColumn;
    int withBar, perLine;
    if (byColumn) {
        withBar = (availableHeight - thickness - 2) / itemSize.y;
        perLine = (availableHeight - 2) / itemSize.y;
    } else {
        withBar = (availableWidth - thickness - 2) / itemSize.x;
        perLine = (availableWidth - 2) / itemSize.x;
    }
    if (!withBar)
        withBar = 1;
    if (!perLine) {
        perLine = 1;
        clipped = true;
    }
    if (withBar != perLine) {
        int lines = (items.size + perLine - 1) / perLine;
        if (byColumn) {
            availableWidth -= 2;
            if (clipped)
                availableWidth -= thickness;
            if (itemSize.x * lines > availableWidth)
                perLine = withBar;
        } else {
            availableHeight -= 2;
            if (clipped)
                availableHeight -= thickness;
            if (itemSize.y * lines > availableHeight)
                perLine = withBar;
        }
    }
    int lines = (items.size + perLine - 1) / perLine;
    if (byColumn) {
        extent.y = perLine;
        extent.x = lines;
    } else {
        extent.x = perLine;
        extent.y = lines;
    }
    extent.x *= itemSize.x;
    extent.y *= itemSize.y;
}
// !FUNC 0x00404390 END

// !FUNC 0x004044f0 BEGIN
/* 4044F0-404524 00034 */
void CListViewer::MapPointToContent(CDSImage::Point* result, const int* point) {
    result->x = point[0];
    result->y = point[1];
    int dx = scroll.x - screenBounds.left - 3;
    int dy = scroll.y - screenBounds.top - 3;
    result->x += dx;
    result->y += dy;
}
// !FUNC 0x004044f0 END

// !FUNC 0x004058f0 BEGIN
/* 4058F0-405923 00033 */
void CListViewer::SetScrollbarValues(int x, int y) {
    if (horizontal->viewFlags & Visible)
        horizontal->CScrollBar_SetValue(x);
    if (vertical->viewFlags & Visible)
        vertical->CScrollBar_SetValue(y);
}
// !FUNC 0x004058f0 END

// !FUNC 0x00405b10 BEGIN
/* 405B10-405B30 00020 */
void CListViewer::SetItemSize(int width, int height) {
    itemSize.Set(width, height);
    UpdateContentSize(bounds);
}
// !FUNC 0x00405b10 END

// !FUNC 0x00405b30 BEGIN
/* 405B30-405BB5 00085 */
CListViewer::Item* CListViewer::HitTestItem(int x, int y) {
    int index;
    if (layoutFlags & ByColumn) {
        int row = y / itemSize.y;
        int rows = extent.y / itemSize.y;
        if (row == rows)
            return 0;
        index = (x / itemSize.x) * rows + row;
    } else {
        int column = x / itemSize.x;
        int columns = extent.x / itemSize.x;
        if (column == columns)
            return 0;
        index = (y / itemSize.y) * columns + column;
    }
    return index >= 0 && index < items.size ? static_cast<Item*>(items.entries[index]) : 0;
}
// !FUNC 0x00405b30 END

// !FUNC 0x00405bc0 BEGIN
/* 405BC0-405BE7 00027 */
void CListViewer::ReindexItemsFrom(int index) {
    int count = items.size;
    for (; index < count; ++index)
        static_cast<Item*>(items.entries[index])->index = index;
}
// !FUNC 0x00405bc0 END

// !FUNC 0x00405bf0 BEGIN
/* 405BF0-405C3A 0004A */
void CListViewer::ClearSelectedItems() {
    if (layoutFlags & NoSelection)
        return;
    int remaining = selected.size;
    while (remaining) {
        Item* item = static_cast<Item*>(selected.entries[--remaining]);
        item->flags &= ~1;
        InvalidateItem(item);
    }
    selected.Clear();
}
// !FUNC 0x00405bf0 END

// !FUNC 0x00405c40 BEGIN
/* 405C40-405C97 00057 */
void CListViewer::ClearContent() {
    ClearSelectedItems();
    int remaining = items.size;
    while (remaining) {
        Item* item = static_cast<Item*>(items.entries[--remaining]);
        item->ReleaseObject();
    }
    items.Clear();
    extent.Set(0, 0);
    UpdateScrollbars(bounds);
}
// !FUNC 0x00405c40 END

// !FUNC 0x00405ca0 BEGIN
/* 405CA0-405DC9 00129 */
bool CListViewer::ScrollToItem(int index) {
    ItemRect rect;
    ContentSize client;
    CListViewer_IndexToItemRect(index, &rect);
    rect.Offset(-scroll.x, -scroll.y);
    CListViewer_GetContentAreaSize(&client);
    if (layoutFlags & ByColumn) {
        if (rect.left < 0) {
            SetScrollbarValues(rect.left + scroll.x, scroll.y);
            return true;
        }
        if (rect.right > client.width) {
            SetScrollbarValues(rect.right + (scroll.x - client.width), scroll.y);
            return true;
        }
    } else {
        if (rect.top < 0) {
            SetScrollbarValues(scroll.x, rect.top + scroll.y);
            return true;
        }
        if (rect.bottom > client.height) {
            SetScrollbarValues(scroll.x, rect.bottom + (scroll.y - client.height));
            return true;
        }
    }
    return false;
}
// !FUNC 0x00405ca0 END

// !FUNC 0x00405dd0 BEGIN
/* 405DD0-405DEB 0001B */
void CListViewer::CDSView_SetRect(CDSRect* rect) {
    UpdateContentSize(*rect);
    CScroller::CDSView_SetRect(rect);
}
// !FUNC 0x00405dd0 END

// !FUNC 0x00405df0 BEGIN
/* 405DF0-405E04 00014 */
CListViewer::Item* CListViewer::FirstVisibleItem() {
    return HitTestItem(scroll.x, scroll.y);
}
// !FUNC 0x00405df0 END

// !FUNC 0x00405e10 BEGIN
/* 405E10-405E9E 0008E */
CListViewer::Item* CListViewer::NextVisibleItem(const Item* current) {
    int next = current->index + 1;
    if (next >= items.size)
        return 0;
    ItemRect rect, visible;
    CListViewer_IndexToItemRect(next, &rect);
    GetVisibleRect(&visible);
    return rect.Overlaps(visible) ? static_cast<Item*>(items.entries[next]) : 0;
}
// !FUNC 0x00405e10 END

// !FUNC 0x00406d00 BEGIN
/* 406D00-406EB0 001B0 */
void CListViewer::RenderContent(const RECT& area) {
    int tint = _Globals::WidgetStateFlags_ToTintColor(viewFlags & (Focused | Disabled));
    ItemRect rect, visible;
    CDSRect previous(0, 0, 0, 0);
    IDSImage* surface = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
    GetContentRect(&rect);
    if (tint == 0xffffff)
        tint = 0xa0a0a0;
    surface->FillRect(&rect, 0, tint);

    Item* item = FirstVisibleItem();
    previous = surface->clip;
    while (item) {
        CListViewer_IndexToItemRect(item->index, &rect);
        rect.Offset(area.left - scroll.x, area.top - scroll.y);
        visible = rect;
        visible.Intersect(previous);
        if (!visible.IsEmpty()) {
            surface->SetClip(visible);
            RenderItem(rect, item);
        }
        item = NextVisibleItem(item);
    }
    surface->SetClip(previous);
}
// !FUNC 0x00406d00 END

// !FUNC 0x00407710 BEGIN
/* 407710-40775F 0004F */
void CListViewer::InsertItemAt(CItemInfo* item, int index) {
    if (index == -1)
        index = items.size;
    items.InsertAt(item, index);
    ReindexItemsFrom(index);
    UpdateContentSize(bounds);
    UpdateScrollbars(bounds);
    Invalidate(0, false);
}
// !FUNC 0x00407710 END

// !FUNC 0x00407f50 BEGIN
/* 407F50-407FC1 00071 */
CListViewer::CListViewer() {}
// !FUNC 0x00407f50 END

// !FUNC 0x00407fd0 BEGIN
/* 407FD0-407FD6 00006 */
ClassRegEntry* CListViewer::GetObjectClassTable() {
    return &DAT_004b33a4;
}
// !FUNC 0x00407fd0 END

// !FUNC 0x00407fe0 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x00407fe0 END

// !FUNC 0x00407ff0 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x00407ff0 END

// !FUNC 0x00408000 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x00408000 END

// !FUNC 0x00408010 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x00408010 END

// !FUNC 0x00408020 BEGIN
/* 408020-4080C9 000A9 */
CListViewer::~CListViewer() {
    ClearContent();
}
// !FUNC 0x00408020 END

// !FUNC 0x004080d0 BEGIN
/* 4080D0-408198 000C8 */
void CListViewer::SetItemSelected(int index, uchar select) {
    if ((layoutFlags & NoSelection) || index < 0 || index >= items.size)
        return;
    Item* item = static_cast<Item*>(items.entries[index]);
    if ((item->flags & 1) == static_cast<uint>(select != 0))
        return;
    if (select) {
        if (!(layoutFlags & MultipleSelection))
            ClearSelectedItems();
        item->flags |= 1;
        selected.Insert(item, 0, true);
    } else {
        item->flags &= ~1;
        selected.Remove(item, 0);
    }
    SendEventIfPresent(parent, 0x400, 0xd0, reinterpret_cast<uint>(this), 0);
    if (!ScrollToItem(index))
        InvalidateItem(item);
}
// !FUNC 0x004080d0 END

// !FUNC 0x004081a0 BEGIN
/* 4081A0-408200 00060 */
void CListViewer::OnMouseDown(const int* point, ushort) {
    if (AcquireKeyboardFocus() && !(layoutFlags & NoSelection)) {
        CDSImage::Point location;
        MapPointToContent(&location, point);
        Item* item = HitTestItem(location.x, location.y);
        if (item)
            SetItemSelected(item->index, true);
    }
}
// !FUNC 0x004081a0 END

// !FUNC 0x00408330 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x00408330 END

// !FUNC 0x00408c00 BEGIN
/* 408C00-408CBA 000BA */
CListViewer::CListViewer(ViewRect area, CDSImage::Point size, uint flags) : CScroller(area) {
    itemSize = size;
    layoutFlags = flags;
    UpdateContentSize(bounds);
}
// !FUNC 0x00408c00 END

// !FUNC 0x004082c0 BEGIN
/* 4082C0-408327 00067 */
void* __cdecl CListViewer::CreateObject() {
    return new CListViewer;
}
// !FUNC 0x004082c0 END

// !FUNC 0x0047b1a0 BEGIN
ClassRegEntry DAT_004b33a4(0x7dc, &DAT_004b3384, CListViewer::CreateObject);
// !FUNC 0x0047b1a0 END

// !FUNC 0x0047ded0 BEGIN
// Compiler-generated cleanup for DAT_004b33a4.
// !FUNC 0x0047ded0 END
