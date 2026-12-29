#include "CScrollBar.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "_Globals.h"
#include "CControls.h"

namespace {
    enum ScrollImage {
        HorizontalThumbHover = 0x10081, VerticalThumbHover,
        HorizontalThumb, VerticalThumb,
        HorizontalThumbPressed, VerticalThumbPressed,
        DownHover, LeftHover, RightHover, UpHover,
        DownArrow, LeftArrow, RightArrow, UpArrow,
        DownPressed, LeftPressed, RightPressed, UpPressed
    };
}

uint verticalScrollImages[9] = {
    UpArrow, UpHover, UpPressed,
    VerticalThumb, VerticalThumbHover, VerticalThumbPressed,
    DownArrow, DownHover, DownPressed
};
uint horizontalScrollImages[9] = {
    LeftArrow, LeftHover, LeftPressed,
    HorizontalThumb, HorizontalThumbHover, HorizontalThumbPressed,
    RightArrow, RightHover, RightPressed
};

CDSObject* CScrollBar::GetOwner() {
    return this;
}

void CScrollBar::ReleaseObject() {
    delete this;
}
// !PROLOGUE END

// !FUNC 0x00402e80 BEGIN
void CScrollBar::DrawHorizontalTrack(IDSImage* image, int x, int y, int endX, int alpha) {
    image->DrawHorizontalLine(x, y, endX, ControlColor::FrameEdge, alpha);
    image->DrawHorizontalLine(x, y + 1, endX, ControlColor::FrameGroove, alpha);
    image->DrawHorizontalLine(x, y + 2, endX, ControlColor::FrameEdge, alpha);
}
// !FUNC 0x00402e80 END

// !FUNC 0x00402ee0 BEGIN
void CScrollBar::DrawVerticalTrack(IDSImage* image, int x, int y, int endY, int alpha) {
    image->DrawVerticalLine(x, y, endY, ControlColor::FrameEdge, alpha);
    image->DrawVerticalLine(x + 1, y, endY, ControlColor::FrameGroove, alpha);
    image->DrawVerticalLine(x + 2, y, endY, ControlColor::FrameEdge, alpha);
}
// !FUNC 0x00402ee0 END

// !FUNC 0x00402f60 BEGIN
void CScrollBar::ClearHover() {
    if (firstArrowState == Hover)
        firstArrowState = Normal;
    if (thumbState == Hover)
        thumbState = Normal;
    if (lastArrowState == Hover)
        lastArrowState = Normal;
}
// !FUNC 0x00402f60 END

// !FUNC 0x00403530 BEGIN
void CScrollBar::Render() {
    const int tint = _Globals::WidgetStateFlags_ToTintColor(viewFlags & (Focused | Disabled));
    FirstArrowBitmap()->opacity = static_cast<uchar>(tint);
    ThumbBitmap()->opacity = static_cast<uchar>(tint);
    LastArrowBitmap()->opacity = static_cast<uchar>(tint);

    IDSImage* surface = dsApp->GetBackBuffer();
    const IDSImage::Point& arrow = parts[FirstArrowImage]->dimensions;
    CDSRect area(0, 0, 0, 0);
    area.SetOrigin(screenBounds.left, screenBounds.top);
    area.SetSize(arrow);
    surface->BlitDispatch(&area, FirstArrowBitmap(), 0, 0);

    IDSImage::Point lastArrow;
    lastArrow.y = screenBounds.bottom - arrow.y;
    lastArrow.x = screenBounds.right - arrow.x;
    area.BottomRight().Set(lastArrow.x + Width(area), lastArrow.y + Height(area));
    area.SetOrigin(lastArrow);
    surface->BlitDispatch(&area, LastArrowBitmap(), 0, 0);

    const IDSImage::Point& thumb = parts[ThumbImage]->dimensions;
    int span, margin;
    if (horizontal) {
        span = Width(screenBounds) - 2 * arrow.x - thumb.x;
        margin = (arrow.y - TrackWidth) / 2;
        const int first = screenBounds.left + arrow.x;
        const int last = screenBounds.right - arrow.x;
        DrawHorizontalTrack(surface, first, screenBounds.top + margin, last, tint);
        DrawHorizontalTrack(surface, first, screenBounds.top + margin + HorizontalTrackGap, last, tint);
    } else {
        span = Height(screenBounds) - 2 * arrow.y - thumb.y;
        margin = (arrow.x - TrackWidth) / 2;
        const int first = screenBounds.top + arrow.y;
        const int last = screenBounds.bottom - arrow.y;
        DrawVerticalTrack(surface, screenBounds.left + margin, first, last, tint);
        DrawVerticalTrack(surface, screenBounds.left + margin + VerticalTrackGap, first, last, tint);
    }

    int position = 0;
    if (Range())
        position = int((longlong(value) - minimum) * span / Range());
    int x, y;
    if (horizontal) {
        x = screenBounds.left + arrow.x + position;
        y = screenBounds.top + margin - 1;
    } else {
        y = screenBounds.top + arrow.y + position;
        x = screenBounds.left + margin - 1;
    }
    area.SetOrigin(x, y);
    area.SetSize(thumb);
    surface->BlitDispatch(&area, ThumbBitmap(), 0, 0);

    FirstArrowBitmap()->opacity = 255;
    ThumbBitmap()->opacity = 255;
    LastArrowBitmap()->opacity = 255;
}
// !FUNC 0x00403530 END

// !FUNC 0x00403860 BEGIN
CScrollBar::Part CScrollBar::HitPart(const int* point) {
    int position, arrow, thumb, trackEnd;
    if (horizontal) {
        position = point[0] - screenBounds.left;
        arrow = parts[FirstArrowImage]->dimensions.x;
        thumb = parts[ThumbImage]->dimensions.x;
        trackEnd = Width(screenBounds) - arrow;
    } else {
        position = point[1] - screenBounds.top;
        arrow = parts[FirstArrowImage]->dimensions.y;
        thumb = parts[ThumbImage]->dimensions.y;
        trackEnd = Height(screenBounds) - arrow;
    }

    if (position < arrow)
        return FirstArrow;
    if (position < trackEnd) {
        int start = arrow;
        if (Range())
            start += int((longlong(value) - minimum) * (trackEnd - thumb - arrow) / Range());
        if (position < start)
            return PageBack;
        return position < start + thumb ? Thumb : PageForward;
    }
    return LastArrow;
}
// !FUNC 0x00403860 END

// !FUNC 0x00403980 BEGIN
void CScrollBar::UpdateHover(const int* point) {
    switch (HitPart(point)) {
    case FirstArrow:
        if (firstArrowState == Normal) {
            ClearHover();
            firstArrowState = Hover;
            Invalidate(0, false);
        }
        break;
    case PageBack:
    case PageForward:
        if (HasHover()) {
            ClearHover();
            Invalidate(0, false);
        }
        break;
    case Thumb:
        if (thumbState == Normal) {
            ClearHover();
            thumbState = Hover;
            Invalidate(0, false);
        }
        break;
    case LastArrow:
        if (lastArrowState == Normal) {
            ClearHover();
            lastArrowState = Hover;
            Invalidate(0, false);
        }
        break;
    }
}
// !FUNC 0x00403980 END

// !FUNC 0x00403a80 BEGIN
void CScrollBar::OnMouseLeave(const int*) {
    if (HasHover()) {
        ClearHover();
        Invalidate(0, false);
    }
}
// !FUNC 0x00403a80 END

// !FUNC 0x00404840 BEGIN
ClassRegEntry* CScrollBar::GetObjectClassTable() {
    return &scrollBarClass;
}
// !FUNC 0x00404840 END

// !FUNC 0x00404850 BEGIN
// !FUNC 0x00404850 END

// !FUNC 0x00404860 BEGIN
// !FUNC 0x00404860 END

// !FUNC 0x00404870 BEGIN
// !FUNC 0x00404870 END

// !FUNC 0x00404880 BEGIN
// !FUNC 0x00404880 END

// !FUNC 0x00404890 BEGIN
// !FUNC 0x00404890 END

// !FUNC 0x00404fe0 BEGIN
void CScrollBar::OnMouseMove(const int* point) {
    if (pressedPart == Thumb && maximum > minimum && pressedByMouse) {
        int span, position;
        if (horizontal) {
            const int arrow = parts[FirstArrowImage]->dimensions.x;
            const int thumb = parts[ThumbImage + Pressed]->dimensions.x;
            span = Width(screenBounds) - 2 * arrow - thumb;
            position = point[0] - screenBounds.left - arrow - thumb / 2 +
                       span / Range() / 2 + 1;
        } else {
            const int arrow = parts[FirstArrowImage]->dimensions.y;
            const int thumb = parts[ThumbImage + Pressed]->dimensions.y;
            span = Height(screenBounds) - 2 * arrow - thumb;
            position = point[1] - screenBounds.top - arrow - thumb / 2 +
                       span / Range() / 2 + 1;
        }
        const int offset = int(longlong(Range()) * position / span);
        CScrollBar_SetValue(minimum + Clamp(offset, 0, Range()));
    } else if (pressedPart == NoPart) {
        UpdateHover(point);
    }
}
// !FUNC 0x00404fe0 END

// !FUNC 0x004063c0 BEGIN
void* __cdecl CScrollBar::CreateObject() {
    return new CScrollBar;
}
// !FUNC 0x004063c0 END

// !FUNC 0x00406430 BEGIN
// !FUNC 0x00406430 END

// !FUNC 0x00405110 BEGIN
bool CScrollBar::HandlePageKeys(uchar key, uchar) {
    if (IsVisible() && pressedPart == NoPart) {
        const uchar backward = BackwardKey();
        const uchar forward = ForwardKey();
        if (dsApp->keyState[VK_CONTROL] & 1) {
            if (key == backward) {
                CScrollBar_SetValue(value - pageStep);
                return true;
            }
            if (key == forward) {
                CScrollBar_SetValue(value + pageStep);
                return true;
            }
        } else {
            if (key == backward) {
                CScrollBar_SetValue(value - lineStep);
                return true;
            }
            if (key == forward) {
                CScrollBar_SetValue(value + lineStep);
                return true;
            }
        }
    }
    return false;
}
// !FUNC 0x00405110 END

// !FUNC 0x00406770 BEGIN
void CScrollBar::OnTimer(uint) {
    uint interval = Scheduler_GetEventSlot(RepeatTimer)->delayMs - AccelerationMs;
    if (interval < MinimumDelayMs)
        interval = MinimumDelayMs;
    Scheduler_SetEventDelayMs(RepeatTimer, interval);
    CScrollBar_SetValue(pressedPart == FirstArrow ? value - lineStep : value + lineStep);
}
// !FUNC 0x00406770 END

// !FUNC 0x004067c0 BEGIN
void CScrollBar::NudgeOnArrowHold(bool backwards) {
    CScrollBar_SetValue(value + (backwards ? -lineStep : lineStep));
    Scheduler_ResumeSlot(RepeatTimer, EventSlot::Now);
    Scheduler_SetEventDelayMs(RepeatTimer, InitialDelayMs);
}
// !FUNC 0x004067c0 END

// !FUNC 0x00406810 BEGIN
void CScrollBar::SetDragMode(Part part, const int* point) {
    switch (part) {
    case NoPart: {
        switch (pressedPart) {
        case FirstArrow:
            firstArrowState = Normal;
            Scheduler_SuspendSlot(RepeatTimer);
            break;
        case Thumb:
            thumbState = Normal;
            break;
        case LastArrow:
            lastArrowState = Normal;
            Scheduler_SuspendSlot(RepeatTimer);
            break;
        }
        const int* cursor = dsApp->mousePosition;
        if (HitTest(cursor))
            UpdateHover(cursor);
        pressedPart = NoPart;
        break;
    }
    case FirstArrow:
        pressedPart = FirstArrow;
        firstArrowState = Pressed;
        NudgeOnArrowHold(true);
        break;
    case PageBack:
        pressedPart = PageBack;
        CScrollBar_SetValue(value - pageStep);
        break;
    case Thumb:
        thumbState = Pressed;
        pressedPart = Thumb;
        dragOrigin.Set(point);
        break;
    case PageForward:
        pressedPart = PageForward;
        CScrollBar_SetValue(value + pageStep);
        break;
    case LastArrow:
        lastArrowState = Pressed;
        pressedPart = LastArrow;
        NudgeOnArrowHold(false);
        break;
    }
    Invalidate(0, false);
}
// !FUNC 0x00406810 END

// !FUNC 0x004069b0 BEGIN
bool CScrollBar::ReleasePageKeys(uchar key, uchar) {
    if (!IsVisible())
        return false;
    if (pressedPart != NoPart && !pressedByMouse) {
        const uchar backward = BackwardKey();
        const uchar forward = ForwardKey();
        if (key == backward && pressedPart == FirstArrow) {
            SetDragMode(NoPart, 0);
            return true;
        }
        if (key == forward && pressedPart == LastArrow) {
            SetDragMode(NoPart, 0);
            return true;
        }
    }
    return false;
}
// !FUNC 0x004069b0 END

// !FUNC 0x00407460 BEGIN
void CScrollBar::OnMouseDown(const int* point, ushort buttons) {
    if (parent->AcquireKeyboardFocus() && buttons == MK_LBUTTON && pressedPart == NoPart) {
        pressedByMouse = true;
        SetDragMode(HitPart(point), point);
        if (pressedPart != PageBack && pressedPart != PageForward)
            ClaimModalFocusOnPress();
    }
}
// !FUNC 0x00407460 END

// !FUNC 0x004074c0 BEGIN
void CScrollBar::OnMouseUp(const int*, ushort buttons) {
    if ((buttons & MK_LBUTTON) && pressedByMouse && pressedPart != NoPart) {
        if (pressedPart != PageBack && pressedPart != PageForward)
            CDSView_OnMouseUpModalInputRefresh();
        SetDragMode(NoPart, 0);
    }
}
// !FUNC 0x004074c0 END

// !FUNC 0x00408370 BEGIN
CScrollBar::CScrollBar(ViewRect area, const uint* resources) {
    IDSStorage* catalog = dsApp->resources;
    const int height = area.bottomRight.y - area.topLeft.y;
    const int width = area.bottomRight.x - area.topLeft.x;
    horizontal = false;
    if (width > height)
        horizontal = true;
    if (!resources)
        resources = horizontal ? horizontalScrollImages : verticalScrollImages;
    for (int i = 0; i < ImageCount; ++i)
        parts[i].AssignResource(catalog->GetResource(resources[i], 0));

    if (horizontal)
        area.bottomRight.y = area.topLeft.y + parts[FirstArrowImage]->dimensions.y;
    else
        area.bottomRight.x = area.topLeft.x + parts[FirstArrowImage]->dimensions.x;
    bounds.SetOrigin(area.topLeft);
    bounds.SetCorner(area.bottomRight.x, area.bottomRight.y);

    firstArrowState = thumbState = lastArrowState = Normal;
    minimum = maximum = value = 0;
    lineStep = 1;
    pageStep = 20;
    pressedPart = NoPart;
    Hide();
    EnableEvents(CDSEventRecord::MouseMove | CDSEventRecord::MouseDown | CDSEventRecord::MouseUp);
    Scheduler_RegisterEventSlot(RepeatTimer, 0, EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat);
}
// !FUNC 0x00408370 END

// !FUNC 0x00404f70 BEGIN
int CScrollBar::CScrollBar_SetValue(int requested) {
    const int next = Clamp(requested, minimum, maximum);
    if (next != value) {
        value = next;
        Invalidate(0, false);
        SendEventIfPresent(parent, CDSEventRecord::Notify, CDSEventRecord::ScrollChanged,
                           reinterpret_cast<uint>(this), 0);
    }
    return value;
}
// !FUNC 0x00404f70 END

// !FUNC 0x004051d0 BEGIN
void CScrollBar::CScrollBar_SetScrollRange(int low, int high) {
    if (low != minimum || high != maximum) {
        minimum = low;
        maximum = high;
        value = Clamp(value, minimum, maximum);
        Invalidate(0, false);
        if (maximum > minimum)
            Show();
        else
            Hide();
    }
}
// !FUNC 0x004051d0 END

// !FUNC 0x0047b020 BEGIN
ClassRegEntry scrollBarClass(CScrollBar::ClassId, &viewClass, CScrollBar::CreateObject);
// !FUNC 0x0047b020 END

// !FUNC 0x0047de50 BEGIN
// !FUNC 0x0047de50 END

// !FUNC 0x0047b050 BEGIN
CDSInterfaceLink scrollBarUpdatedLink(&scrollBarClass, &updatedInterface,
    CastClassInterface<CScrollBar, IDSUpdated>);
// !FUNC 0x0047b050 END

// !FUNC 0x0047de60 BEGIN
// !FUNC 0x0047de60 END
