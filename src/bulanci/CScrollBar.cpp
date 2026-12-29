#include "CScrollBar.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CControls.h"
#include "GameResource.h"

uint CScrollBar::verticalImages[ImageCount] = {
    GameResource::UpArrow, GameResource::UpHover, GameResource::UpPressed,
    GameResource::VerticalThumb, GameResource::VerticalThumbHover, GameResource::VerticalThumbPressed,
    GameResource::DownArrow, GameResource::DownHover, GameResource::DownPressed
};
uint CScrollBar::horizontalImages[ImageCount] = {
    GameResource::LeftArrow, GameResource::LeftHover, GameResource::LeftPressed,
    GameResource::HorizontalThumb, GameResource::HorizontalThumbHover, GameResource::HorizontalThumbPressed,
    GameResource::RightArrow, GameResource::RightHover, GameResource::RightPressed
};

CDSObject* CScrollBar::GetOwner() {
    return this;
}

void CScrollBar::ReleaseObject() {
    delete this;
}

void CScrollBar::DrawHorizontalTrack(IDSImage* image, int x, int y, int endX, int alpha) {
    image->DrawHorizontalLine(x, y, endX, ControlColor::FrameEdge, alpha);
    image->DrawHorizontalLine(x, y + 1, endX, ControlColor::FrameGroove, alpha);
    image->DrawHorizontalLine(x, y + 2, endX, ControlColor::FrameEdge, alpha);
}

void CScrollBar::DrawVerticalTrack(IDSImage* image, int x, int y, int endY, int alpha) {
    image->DrawVerticalLine(x, y, endY, ControlColor::FrameEdge, alpha);
    image->DrawVerticalLine(x + 1, y, endY, ControlColor::FrameGroove, alpha);
    image->DrawVerticalLine(x + 2, y, endY, ControlColor::FrameEdge, alpha);
}

void CScrollBar::ClearHover() {
    if (firstArrowState == Hover)
        firstArrowState = Normal;
    if (thumbState == Hover)
        thumbState = Normal;
    if (lastArrowState == Hover)
        lastArrowState = Normal;
}

void CScrollBar::Render() {
    const int tint = ControlColor::GetTint(viewFlags & (Focused | Disabled));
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
    area.BottomRight().Set(lastArrow.x + RectWidth(area), lastArrow.y + RectHeight(area));
    area.SetOrigin(lastArrow);
    surface->BlitDispatch(&area, LastArrowBitmap(), 0, 0);

    const IDSImage::Point& thumb = parts[ThumbImage]->dimensions;
    int span, margin;
    if (horizontal) {
        span = RectWidth(screenBounds) - 2 * arrow.x - thumb.x;
        margin = (arrow.y - TrackWidth) / 2;
        const int first = screenBounds.left + arrow.x;
        const int last = screenBounds.right - arrow.x;
        DrawHorizontalTrack(surface, first, screenBounds.top + margin, last, tint);
        DrawHorizontalTrack(surface, first, screenBounds.top + margin + HorizontalTrackGap, last, tint);
    } else {
        span = RectHeight(screenBounds) - 2 * arrow.y - thumb.y;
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

    FirstArrowBitmap()->opacity = ControlColor::Opaque;
    ThumbBitmap()->opacity = ControlColor::Opaque;
    LastArrowBitmap()->opacity = ControlColor::Opaque;
}

CScrollBar::Part CScrollBar::HitPart(const IDSImage::Point* point) {
    int position, arrow, thumb, trackEnd;
    if (horizontal) {
        position = point->x - screenBounds.left;
        arrow = parts[FirstArrowImage]->dimensions.x;
        thumb = parts[ThumbImage]->dimensions.x;
        trackEnd = RectWidth(screenBounds) - arrow;
    } else {
        position = point->y - screenBounds.top;
        arrow = parts[FirstArrowImage]->dimensions.y;
        thumb = parts[ThumbImage]->dimensions.y;
        trackEnd = RectHeight(screenBounds) - arrow;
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

void CScrollBar::UpdateHover(const IDSImage::Point* point) {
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

void CScrollBar::OnMouseLeave(const IDSImage::Point*) {
    if (HasHover()) {
        ClearHover();
        Invalidate(0, false);
    }
}

ClassRegEntry* CScrollBar::GetObjectClassTable() {
    return &scrollBarClass;
}

void CScrollBar::OnMouseMove(const IDSImage::Point* point) {
    if (pressedPart == Thumb && maximum > minimum && pressedByMouse) {
        int span, position;
        if (horizontal) {
            const int arrow = parts[FirstArrowImage]->dimensions.x;
            const int thumb = parts[ThumbImage + Pressed]->dimensions.x;
            span = RectWidth(screenBounds) - 2 * arrow - thumb;
            position = point->x - screenBounds.left - arrow - thumb / 2 +
                       span / Range() / 2 + 1;
        } else {
            const int arrow = parts[FirstArrowImage]->dimensions.y;
            const int thumb = parts[ThumbImage + Pressed]->dimensions.y;
            span = RectHeight(screenBounds) - 2 * arrow - thumb;
            position = point->y - screenBounds.top - arrow - thumb / 2 +
                       span / Range() / 2 + 1;
        }
        const int offset = int(longlong(Range()) * position / span);
        SetValue(minimum + Clamp(offset, 0, Range()));
    } else if (pressedPart == NoPart) {
        UpdateHover(point);
    }
}

void* __cdecl CScrollBar::CreateObject() {
    return new CScrollBar;
}

bool CScrollBar::HandlePageKeys(uchar key, uchar) {
    if (IsVisible() && pressedPart == NoPart) {
        const uchar backward = BackwardKey();
        const uchar forward = ForwardKey();
        if (dsApp->GetKeyState(VK_CONTROL) & CDSApp::KeyDown) {
            if (key == backward) {
                SetValue(value - pageStep);
                return true;
            }
            if (key == forward) {
                SetValue(value + pageStep);
                return true;
            }
        } else {
            if (key == backward) {
                SetValue(value - lineStep);
                return true;
            }
            if (key == forward) {
                SetValue(value + lineStep);
                return true;
            }
        }
    }
    return false;
}

void CScrollBar::OnTimer(uint) {
    uint interval = GetEventSlot(RepeatTimer)->delayMs - AccelerationMs;
    if (interval < MinimumDelayMs)
        interval = MinimumDelayMs;
    SetEventDelayMs(RepeatTimer, interval);
    SetValue(pressedPart == FirstArrow ? value - lineStep : value + lineStep);
}

void CScrollBar::NudgeOnArrowHold(bool backwards) {
    SetValue(value + (backwards ? -lineStep : lineStep));
    ResumeSlot(RepeatTimer, EventSlot::Now);
    SetEventDelayMs(RepeatTimer, InitialDelayMs);
}

void CScrollBar::SetDragMode(Part part, const IDSImage::Point* point) {
    switch (part) {
    case NoPart: {
        switch (pressedPart) {
        case FirstArrow:
            firstArrowState = Normal;
            SuspendSlot(RepeatTimer);
            break;
        case Thumb:
            thumbState = Normal;
            break;
        case LastArrow:
            lastArrowState = Normal;
            SuspendSlot(RepeatTimer);
            break;
        }
        const IDSImage::Point* cursor = dsApp->GetMousePosition();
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
        SetValue(value - pageStep);
        break;
    case Thumb:
        thumbState = Pressed;
        pressedPart = Thumb;
        dragOrigin = *point;
        break;
    case PageForward:
        pressedPart = PageForward;
        SetValue(value + pageStep);
        break;
    case LastArrow:
        lastArrowState = Pressed;
        pressedPart = LastArrow;
        NudgeOnArrowHold(false);
        break;
    }
    Invalidate(0, false);
}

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

void CScrollBar::OnMouseDown(const IDSImage::Point* point, ushort buttons) {
    if (parent->AcquireKeyboardFocus() && buttons == MK_LBUTTON && pressedPart == NoPart) {
        pressedByMouse = true;
        SetDragMode(HitPart(point), point);
        if (pressedPart != PageBack && pressedPart != PageForward)
            CaptureMouse();
    }
}

void CScrollBar::OnMouseUp(const IDSImage::Point*, ushort buttons) {
    if ((buttons & MK_LBUTTON) && pressedByMouse && pressedPart != NoPart) {
        if (pressedPart != PageBack && pressedPart != PageForward)
            ReleaseMouseCapture();
        SetDragMode(NoPart, 0);
    }
}

CScrollBar::CScrollBar(ViewRect area, const uint* resources) {
    IDSStorage* catalog = dsApp->resources;
    const int height = area.bottomRight.y - area.topLeft.y;
    const int width = area.bottomRight.x - area.topLeft.x;
    horizontal = false;
    if (width > height)
        horizontal = true;
    if (!resources)
        resources = horizontal ? horizontalImages : verticalImages;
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
    RegisterEventSlot(RepeatTimer, 0, EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat);
}

int CScrollBar::SetValue(int requested) {
    const int next = Clamp(requested, minimum, maximum);
    if (next != value) {
        value = next;
        Invalidate(0, false);
        SendControlEvent(CDSEventRecord::Notify, CDSEventRecord::ScrollChanged);
    }
    return value;
}

void CScrollBar::SetRange(int low, int high) {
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

ClassRegEntry scrollBarClass(CScrollBar::ClassId, &viewClass, CScrollBar::CreateObject);

CDSInterfaceLink scrollBarUpdatedLink(&scrollBarClass, &updatedInterface,
    CastClassInterface<CScrollBar, IDSUpdated>);
