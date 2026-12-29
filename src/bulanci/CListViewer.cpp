#include "CListViewer.h"

// !PROLOGUE BEGIN
#include "CScrollBar.h"
// !PROLOGUE END

// !FUNC 0x00404100 BEGIN
/* 404100-404110 00010 */
int CListViewer::CListViewer_GetScrollbarThickness() {
    const RECT& track = horizontal->bounds;
    return track.bottom - track.top;
}
// !FUNC 0x00404100 END

// !FUNC 0x004041e0 BEGIN
/* 4041E0-404232 00052 */
void CListViewer::CListViewer_GetContentAreaSize(ContentSize* size) {
    int clientHeight = bounds.bottom - bounds.top;
    size->width = bounds.right - bounds.left;
    size->height = clientHeight;
    size->width -= 6;
    size->height -= 6;
    int thickness = CListViewer_GetScrollbarThickness();
    if (horizontal->viewFlags & Visible)
        size->height -= thickness;
    if (vertical->viewFlags & Visible)
        size->width -= thickness;
}
// !FUNC 0x004041e0 END

// !FUNC 0x00404240 BEGIN
/* 404240-404289 00049 */
void CListViewer::GetVisibleRect(RECT* rect) {
    ContentSize client;
    CListViewer_GetContentAreaSize(&client);
    rect->left = scroll.x;
    rect->top = scroll.y;
    rect->right = rect->left + client.width;
    rect->bottom = rect->top + client.height;
}
// !FUNC 0x00404240 END


// !FUNC 0x00404290 BEGIN
/* 404290-404318 00088 */
void CListViewer::CListViewer_IndexToItemRect(int index, RECT* rect) {
    if (layoutFlags & ByColumn) {
        int rows = height / itemHeight;
        rect->left = index / rows;
        rect->top = index - rect->left * rows;
    } else {
        int columns = width / itemWidth;
        rect->top = index / columns;
        rect->left = index - rect->top * columns;
    }
    rect->left *= itemWidth;
    rect->top *= itemHeight;
    int bottom = rect->top + itemHeight;
    int right = rect->left + itemWidth;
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

// !FUNC 0x00405b30 BEGIN
/* 405B30-405BB5 00085 */
void* CListViewer::CListViewer_HitTestItem(int x, int y) {
    int index;
    if (layoutFlags & ByColumn) {
        int row = y / itemHeight;
        int rows = height / itemHeight;
        if (row == rows)
            return 0;
        index = (x / itemWidth) * rows + row;
    } else {
        int column = x / itemWidth;
        int columns = width / itemWidth;
        if (column == columns)
            return 0;
        index = (y / itemHeight) * columns + column;
    }
    return index >= 0 && index < items.size ? items.entries[index] : 0;
}
// !FUNC 0x00405b30 END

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
    width = 0;
    height = 0;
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
uchar CListViewer::CListViewer_OnMouseClick(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00405dd0 END

// !FUNC 0x00405df0 BEGIN
/* 405DF0-405E04 00014 */
void* CListViewer::CListViewer_RefreshHitTestAtScroll() {
    return CListViewer_HitTestItem(scroll.x, scroll.y);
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
    if (rect.Overlaps(visible))
        return static_cast<Item*>(items.entries[next]);
    return 0;
}
// !FUNC 0x00405e10 END

// !FUNC 0x00406d00 BEGIN
/* 406D00-406EB0 001B0 */
uchar CListViewer::CListViewer_RenderItems(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00406d00 END

// !FUNC 0x00407f50 BEGIN
/* 407F50-407FC1 00071 */
CListViewer::CListViewer() : itemWidth(0), itemHeight(0) {}
// !FUNC 0x00407f50 END

// !FUNC 0x00407fd0 BEGIN
/* 407FD0-407FD6 00006 */
char** CListViewer::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b33a4);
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
        Item* item = static_cast<Item*>(CListViewer_HitTestItem(location.x, location.y));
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
void* CListViewer::CListViewer_BuildAt(int param_1, int param_2, uint param_3, int param_4, int param_5, int param_6, uint param_7) { STUB_BODY(); return 0; }
// !FUNC 0x00408c00 END

