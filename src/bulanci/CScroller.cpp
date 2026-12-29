#include "CControls.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"

using ControlLayout::FrameWidth;
using ControlLayout::FrameInset;

void CScroller::OnTimer(uint) {
    Invalidate(0, false);
    pendingScrolls = 0;
    SuspendSlot(ScrollTimer);
}

CScroller::CScroller() : horizontal(0), vertical(0) {}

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
    horizontal->SetSize(
        needVertical ? viewWidth - thickness - FrameInset : viewWidth - FrameInset, thickness);
    vertical->SetRange(0, needVertical ? extent.y - availableHeight : 0);
    vertical->SetSize(
        thickness, needHorizontal ? viewHeight - thickness - FrameInset : viewHeight - FrameInset);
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
