#include "CControls.h"
#include "GameEvent.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"

using ControlLayout::FrameWidth;
using ControlLayout::FrameInset;

void CScroller::OnTimer(uint) {
    Invalidate(0, false);
    pendingScrolls = 0;
    SuspendSlot(ScrollTimer);
}

CScroller::CScroller()
    : horizontal(0), vertical(0) {}

ClassRegEntry* CScroller::GetObjectClassTable() {
    return &classInfo;
}

void CScroller::ResetScrollSchedulerSlot() {
    if (GetEventSlot(ScrollTimer)->IsSuspended())
        ResumeSlot(ScrollTimer, EventSlot::Now);
    SetEventLastFireMs(ScrollTimer, EventSlot::Now);
    ++pendingScrolls;
}

void CScroller::OnEvent(ushort eventId, uint sender, uint data) {
    CDSView::OnEvent(eventId, sender, data);
    if (eventId == CDSEventRecord::ScrollChanged) {
        if (EventSender(sender) == horizontal) {
            scroll.x = horizontal->Value();
            ResetScrollSchedulerSlot();
        } else if (EventSender(sender) == vertical) {
            scroll.y = vertical->Value();
            ResetScrollSchedulerSlot();
        }
    }
}

void* __cdecl CScroller::CreateObject() {
    return new CScroller;
}

bool CScroller::OnKeyDown(uchar key, bool systemKey) {
    if (horizontal->HandlePageKeys(key, systemKey))
        return true;
    if (vertical->HandlePageKeys(key, systemKey))
        return true;
    return false;
}

void CScroller::SetBounds(CDSRect* rect) {
    CDSView::SetBounds(rect);
    UpdateScrollbars(bounds);
}

bool CScroller::OnKeyUp(uchar key, bool systemKey) {
    if (horizontal->ReleasePageKeys(key, systemKey))
        return true;
    if (vertical->ReleasePageKeys(key, systemKey))
        return true;
    return false;
}

CScroller::CScroller(ViewRect area) {
    bounds.SetOrigin(area.topLeft);
    bounds.SetCorner(area.bottomRight.x, area.bottomRight.y);
    area.bottomRight.x = area.topLeft.x + InitialBarSize;
    vertical = new CScrollBar(area, 0);
    area = GetBounds();
    area.bottomRight.y = area.topLeft.y + InitialBarSize;
    horizontal = new CScrollBar(area, 0);

    const int barHeight = horizontal->GetBounds().Height();
    const int barWidth = vertical->GetBounds().Width();
    vertical->SetPosition(GetBounds().Width() - barWidth - FrameWidth, FrameWidth);
    vertical->GrowBy(0, -FrameInset - barHeight);
    vertical->SetAnchors(AdjustLeft | AdjustRight | AdjustBottom);
    horizontal->SetPosition(FrameWidth, GetBounds().Height() - barHeight - FrameWidth);
    horizontal->GrowBy(-FrameInset - barWidth, 0);
    horizontal->SetAnchors(AdjustTop | AdjustRight | AdjustBottom);
    AddChild(vertical);
    AddChild(horizontal);

    scroll = CDSImage::Point(0, 0);
    EnableEvents(CDSEventRecord::KeyDown | CDSEventRecord::KeyUp | CDSEventRecord::MouseMove |
                 CDSEventRecord::MouseDown | CDSEventRecord::MouseUp | CDSEventRecord::Notify);
    EnableOptions(Focusable);
    RegisterEventSlot(ScrollTimer, ScrollDelayMs, EventSlot::Suspended | EventSlot::Repeat);
    pendingScrolls = 0;
}

void CScroller::UpdateScrollbars(const RECT& area) {
    const RECT& bar = vertical->GetBounds();
    int thickness = bar.right - bar.left;
    int viewWidth = Width();
    int viewHeight = Height();
    int availableWidth = area.right - area.left - FrameInset;
    int availableHeight = area.bottom - area.top - FrameInset;
    bool needHorizontal, needVertical;
    for (int pass = 0; pass < 2; ++pass) {
        needHorizontal = extent.x > availableWidth;
        needVertical = extent.y > availableHeight;
        availableWidth = area.right - (needVertical ? thickness : 0) - area.left - FrameInset;
        availableHeight = area.bottom - (needHorizontal ? thickness : 0) - area.top - FrameInset;
    }
    horizontal->SetRange(0, needHorizontal ? extent.x - availableWidth : 0);
    horizontal->SetSize(needVertical ? viewWidth - thickness - FrameInset : viewWidth - FrameInset, thickness);
    vertical->SetRange(0, needVertical ? extent.y - availableHeight : 0);
    vertical->SetSize(thickness, needHorizontal ? viewHeight - thickness - FrameInset : viewHeight - FrameInset);
    scroll.Set(horizontal->Value(), vertical->Value());
}

ClassRegEntry CScroller::classInfo(ClassId, &CDSView::classInfo, CreateObject);

CDSInterfaceLink CScroller::updatedLink(&classInfo, &IDSUpdated::interfaceInfo,
    CastClassInterface<CScroller, IDSUpdated>);

CDSObject* CScroller::GetOwner() {
    return this;
}

void CScroller::ReleaseObject() {
    delete this;
}

int CScroller::GetScrollbarThickness() {
    return horizontal->GetBounds().Height();
}

void CScroller::GetContentRect(CDSRect* rect) {
    rect->SetOrigin(screenBounds.left + FrameWidth, screenBounds.top + FrameWidth);
    rect->BottomRight().Set(screenBounds.right - FrameWidth, screenBounds.bottom - FrameWidth);
    int thickness = GetScrollbarThickness();
    if (horizontal->IsVisible())
        rect->bottom -= thickness;
    if (vertical->IsVisible())
        rect->right -= thickness;
}

void CListViewer::GetContentAreaSize(ContentSize* size) {
    int clientHeight = Height();
    size->width = Width();
    size->height = clientHeight;
    size->width -= FrameInset;
    size->height -= FrameInset;
    int thickness = GetScrollbarThickness();
    if (horizontal->IsVisible())
        size->height -= thickness;
    if (vertical->IsVisible())
        size->width -= thickness;
}

void CListViewer::GetVisibleRect(CDSRect* rect) {
    ContentSize client;
    GetContentAreaSize(&client);
    rect->SetOrigin(scroll);
    rect->BottomRight().Set(rect->left + client.width, rect->top + client.height);
}

void CListViewer::GetItemRect(int index, RECT* rect) {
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

void CListViewer::InvalidateItem(Item* item) {
    CDSRect rect(0, 0, 0, 0);
    GetItemRect(item->index, &rect);
    rect.Offset(FrameWidth - scroll.x, FrameWidth - scroll.y);
    Invalidate(&rect, false);
}

static inline int LineCount(int items, int itemsPerLine) {
    return (items + itemsPerLine - 1) / itemsPerLine;
}

void CListViewer::UpdateContentSize(const RECT& area) {
    if (!items.size) {
        extent.Set(0, 0);
        return;
    }

    const int padding = 2;
    int availableWidth = area.right - area.left;
    int availableHeight = area.bottom - area.top;
    int thickness = GetScrollbarThickness();
    bool itemClipped = false;
    int itemsWithBar, itemsPerLine;
    if (layoutFlags & ByColumn) {
        itemsWithBar = (availableHeight - thickness - padding) / itemSize.y;
        itemsPerLine = (availableHeight - padding) / itemSize.y;
    } else {
        itemsWithBar = (availableWidth - thickness - padding) / itemSize.x;
        itemsPerLine = (availableWidth - padding) / itemSize.x;
    }
    if (!itemsWithBar)
        itemsWithBar = 1;
    if (!itemsPerLine) {
        itemsPerLine = 1;
        itemClipped = true;
    }
    if (itemsWithBar != itemsPerLine) {
        int lines = LineCount(items.size, itemsPerLine);
        if (layoutFlags & ByColumn) {
            int room = availableWidth - padding;
            if (itemClipped)
                room -= thickness;
            if (itemSize.x * lines > room)
                itemsPerLine = itemsWithBar;
        } else {
            int room = availableHeight - padding;
            if (itemClipped)
                room -= thickness;
            if (itemSize.y * lines > room)
                itemsPerLine = itemsWithBar;
        }
    }
    if (layoutFlags & ByColumn) {
        extent.y = itemsPerLine;
        extent.x = LineCount(items.size, itemsPerLine);
    } else {
        extent.x = itemsPerLine;
        extent.y = LineCount(items.size, itemsPerLine);
    }
    extent.x *= itemSize.x;
    extent.y *= itemSize.y;
}

void CListViewer::MapPointToContent(CDSImage::Point* result, const IDSImage::Point* point) {
    *result = *point;
    int dx = scroll.x - screenBounds.left - FrameWidth;
    int dy = scroll.y - screenBounds.top - FrameWidth;
    result->x += dx;
    result->y += dy;
}

void CListViewer::SetScrollbarValues(int x, int y) {
    if (horizontal->IsVisible())
        horizontal->SetValue(x);
    if (vertical->IsVisible())
        vertical->SetValue(y);
}

void CListViewer::SetItemSize(int width, int height) {
    itemSize.Set(width, height);
    UpdateContentSize(bounds);
}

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
    return index >= 0 && index < items.size ? ItemAt(index) : 0;
}

void CListViewer::ReindexItemsFrom(int index) {
    int count = items.size;
    for (; index < count; ++index)
        ItemAt(index)->index = index;
}

void CListViewer::ClearSelectedItems() {
    if (layoutFlags & NoSelection)
        return;
    int remaining = selected.size;
    while (remaining) {
        Item* item = SelectedItemAt(--remaining);
        item->flags &= ~Item::Selected;
        InvalidateItem(item);
    }
    selected.Clear();
}

void CListViewer::ClearContent() {
    ClearSelectedItems();
    int remaining = items.size;
    while (remaining) {
        Item* item = ItemAt(--remaining);
        item->ReleaseObject();
    }
    items.Clear();
    extent.Set(0, 0);
    UpdateScrollbars(bounds);
}

bool CListViewer::ScrollToItem(int index) {
    CDSRect rect(0, 0, 0, 0);
    ContentSize client;
    GetItemRect(index, &rect);
    rect.Offset(-scroll.x, -scroll.y);
    GetContentAreaSize(&client);
    const CDSImage::Point& position = scroll;
    if (layoutFlags & ByColumn) {
        if (rect.left < 0) {
            SetScrollbarValues(position.x + rect.left, position.y);
            return true;
        }
        if (rect.right > client.width) {
            SetScrollbarValues(position.x + (rect.right - client.width), position.y);
            return true;
        }
    } else {
        if (rect.top < 0) {
            SetScrollbarValues(position.x, position.y + rect.top);
            return true;
        }
        if (rect.bottom > client.height) {
            SetScrollbarValues(position.x, position.y + (rect.bottom - client.height));
            return true;
        }
    }
    return false;
}

void CListViewer::SetBounds(CDSRect* rect) {
    UpdateContentSize(*rect);
    CScroller::SetBounds(rect);
}

CListViewer::Item* CListViewer::FirstVisibleItem() {
    return HitTestItem(scroll.x, scroll.y);
}

CListViewer::Item* CListViewer::NextVisibleItem(const Item* current) {
    int next = current->index + 1;
    if (next >= items.size)
        return 0;
    CDSRect rect(0, 0, 0, 0), visible(0, 0, 0, 0);
    GetItemRect(next, &rect);
    GetVisibleRect(&visible);
    return rect.Overlaps(visible) ? ItemAt(next) : 0;
}

void CListViewer::InsertItemAt(CItemInfo* item, int index) {
    if (index == Append)
        index = items.size;
    items.InsertAt(item, index);
    ReindexItemsFrom(index);
    UpdateContentSize(bounds);
    UpdateScrollbars(bounds);
    Invalidate(0, false);
}

CListViewer::CListViewer() {}

ClassRegEntry* CListViewer::GetObjectClassTable() {
    return &classInfo;
}

CListViewer::~CListViewer() {
    ClearContent();
}

void CListViewer::SetItemSelected(int index, uchar select) {
    if ((layoutFlags & NoSelection) || index < 0 || index >= items.size)
        return;
    Item* item = ItemAt(index);
    if ((item->flags & Item::Selected) == (select ? Item::Selected : 0))
        return;
    if (select) {
        if (!(layoutFlags & MultipleSelection))
            ClearSelectedItems();
        item->flags |= Item::Selected;
        selected.Insert(item, 0, true);
    } else {
        item->flags &= ~Item::Selected;
        selected.Remove(item, 0);
    }
    SendEventIfPresent(parent, CDSEventRecord::Broadcast, GameEvent::SelectionChanged,
                       CDSEventRecord::SenderData(this), 0);
    if (!ScrollToItem(index))
        InvalidateItem(item);
}

void CListViewer::OnMouseDown(const IDSImage::Point* point, ushort) {
    if (AcquireKeyboardFocus() && !(layoutFlags & NoSelection)) {
        CDSImage::Point location;
        MapPointToContent(&location, point);
        Item* item = HitTestItem(location.x, location.y);
        if (item)
            SetItemSelected(item->index, true);
    }
}

CListViewer::CListViewer(ViewRect area, CDSImage::Point size, uint flags) : CScroller(area) {
    itemSize = size;
    layoutFlags = flags;
    UpdateContentSize(bounds);
}

void* __cdecl CListViewer::CreateObject() {
    return new CListViewer;
}

ClassRegEntry CListViewer::classInfo(ClassId, &CScroller::classInfo, CreateObject);
