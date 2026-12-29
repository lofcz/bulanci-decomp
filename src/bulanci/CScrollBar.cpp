#include "CScrollBar.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "_Globals.h"

// Each orientation has normal, hover and pressed images for both arrows and the thumb.
uint DAT_004ae5a0[9] = {
    0x1008e, 0x1008a, 0x10092, 0x10084, 0x10082, 0x10086, 0x1008b, 0x10087, 0x1008f
};
uint DAT_004ae5c4[9] = {
    0x1008c, 0x10088, 0x10090, 0x10083, 0x10081, 0x10085, 0x1008d, 0x10089, 0x10091
};

CDSObject* CScrollBar::GetOwner() {
    return this;
}

void CScrollBar::ReleaseObject() {
    delete this;
}
// !PROLOGUE END

// !FUNC 0x00402e80 BEGIN
/* 402E80-402ED5 00055 */
void CScrollBar::DrawHorizontalTrack(IDSImage* image, int x, int y, int endX, int alpha) {
    image->DrawHorizontalLine(x, y, endX, 0xb7b7b7, alpha);
    image->DrawHorizontalLine(x, y + 1, endX, 0x575757, alpha);
    image->DrawHorizontalLine(x, y + 2, endX, 0xb7b7b7, alpha);
}
// !FUNC 0x00402e80 END

// !FUNC 0x00402ee0 BEGIN
/* 402EE0-402F35 00055 */
void CScrollBar::DrawVerticalTrack(IDSImage* image, int x, int y, int endY, int alpha) {
    image->DrawVerticalLine(x, y, endY, 0xb7b7b7, alpha);
    image->DrawVerticalLine(x + 1, y, endY, 0x575757, alpha);
    image->DrawVerticalLine(x + 2, y, endY, 0xb7b7b7, alpha);
}
// !FUNC 0x00402ee0 END

// !FUNC 0x00402f60 BEGIN
/* 402F60-402FA9 00049 */
void CScrollBar::ClearHover() {
    // Each part has two state bits. Only state 1 is transient hover.
    if ((partStates & 0x03) == 0x01)
        partStates &= ~0x03;
    if ((partStates & 0x0c) == 0x04)
        partStates &= ~0x0c;
    if ((partStates & 0x30) == 0x10)
        partStates &= ~0x30;
}
// !FUNC 0x00402f60 END

// !FUNC 0x00403530 BEGIN
/* 403530-403860 00330 */
void CScrollBar::Render() {
    const int color = _Globals::WidgetStateFlags_ToTintColor(viewFlags & (Focused | Disabled));
    FirstArrowBitmap()->opacity = uchar(color);
    ThumbBitmap()->opacity = uchar(color);
    LastArrowBitmap()->opacity = uchar(color);

    IDSImage* surface = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
    const IDSImage::Point& arrow = parts[FirstArrowImage]->dimensions;
    CDSRect area(0, 0, 0, 0);
    area.SetOrigin(screenBounds.left, screenBounds.top);
    area.SetSize(arrow);
    surface->BlitDispatch(&area, FirstArrowBitmap(), 0, 0);

    // Q14: The far arrow's vertical position is calculated before its horizontal one.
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
        margin = (arrow.y - 9) / 2;
        const int first = screenBounds.left + arrow.x;
        const int last = screenBounds.right - arrow.x;
        DrawHorizontalTrack(surface, first, screenBounds.top + margin, last, color);
        DrawHorizontalTrack(surface, first, screenBounds.top + margin + 6, last, color);
    } else {
        span = Height(screenBounds) - 2 * arrow.y - thumb.y;
        margin = (arrow.x - 9) / 2;
        const int first = screenBounds.top + arrow.y;
        const int last = screenBounds.bottom - arrow.y;
        DrawVerticalTrack(surface, screenBounds.left + margin, first, last, color);
        DrawVerticalTrack(surface, screenBounds.left + margin + 9, first, last, color);
    }

    int position = 0;
    if (maximum - minimum)
        position = int((longlong(value) - minimum) * span / (maximum - minimum));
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
/* 403860-40397C 0011C */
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
        if (maximum - minimum)
            start += int((longlong(value) - minimum) * (trackEnd - thumb - arrow) / (maximum - minimum));
        if (position < start)
            return PageBack;
        return position < start + thumb ? Thumb : PageForward;
    }
    return LastArrow;
}
// !FUNC 0x00403860 END

// !FUNC 0x00403980 BEGIN
/* 403980-403A5D 000DD */
void CScrollBar::UpdateHover(const int* point) {
    switch (HitPart(point)) {
    case FirstArrow:
        if (!(partStates & 0x03)) {
            ClearHover();
            partStates = (partStates & ~0x03) | 0x01;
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
        if (!(partStates & 0x0c)) {
            ClearHover();
            partStates = (partStates & ~0x0c) | 0x04;
            Invalidate(0, false);
        }
        break;
    case LastArrow:
        if (!(partStates & 0x30)) {
            ClearHover();
            partStates = (partStates & ~0x30) | 0x10;
            Invalidate(0, false);
        }
        break;
    }
}
// !FUNC 0x00403980 END

// !FUNC 0x00403a80 BEGIN
/* 403A80-403AB3 00033 */
void CScrollBar::OnMouseLeave(const int*) {
    if (HasHover()) {
        ClearHover();
        Invalidate(0, false);
    }
}
// !FUNC 0x00403a80 END

// !FUNC 0x00404790 BEGIN
/* 404790-404838 000A8 */
CScrollBar::CScrollBar() {}
// !FUNC 0x00404790 END

// !FUNC 0x00404840 BEGIN
/* 404840-404846 00006 */
ClassRegEntry* CScrollBar::GetObjectClassTable() {
    return &DAT_004b3314;
}
// !FUNC 0x00404840 END

// !FUNC 0x00404850 BEGIN
/* 404850-404858 00008 */
// Compiler-generated deleting destructor for IDSUpdated.
// !FUNC 0x00404850 END

// !FUNC 0x00404860 BEGIN
/* 404860-404868 00008 */
// Compiler-generated deleting destructor for IDSEventHandler.
// !FUNC 0x00404860 END

// !FUNC 0x00404870 BEGIN
/* 404870-404878 00008 */
// Compiler-generated deleting destructor for IDSUserData.
// !FUNC 0x00404870 END

// !FUNC 0x00404880 BEGIN
/* 404880-404888 00008 */
// Compiler-generated deleting destructor for IDSStreamable.
// !FUNC 0x00404880 END

// !FUNC 0x00404890 BEGIN
/* 404890-404909 00079 */
// The implicit destructor releases all nine image references and both bases.
// !FUNC 0x00404890 END

// !FUNC 0x00404fe0 BEGIN
/* 404FE0-40510F 0012F */
void CScrollBar::OnMouseMove(const int* point) {
    if (pressed == Thumb && maximum > minimum && mouseDown) {
        int span, position;
        if (horizontal) {
            const int arrow = parts[FirstArrowImage]->dimensions.x;
            const int thumb = parts[ThumbImage + 2]->dimensions.x;
            span = Width(screenBounds) - 2 * arrow - thumb;
            position = point[0] - screenBounds.left - arrow - thumb / 2 +
                       span / (maximum - minimum) / 2 + 1;
        } else {
            const int arrow = parts[FirstArrowImage]->dimensions.y;
            const int thumb = parts[ThumbImage + 2]->dimensions.y;
            span = Height(screenBounds) - 2 * arrow - thumb;
            position = point[1] - screenBounds.top - arrow - thumb / 2 +
                       span / (maximum - minimum) / 2 + 1;
        }
        const int offset = int(longlong(maximum - minimum) * position / span);
        CScrollBar_SetValue(minimum + Clamp(offset, 0, maximum - minimum));
    } else if (pressed == NoPart) {
        UpdateHover(point);
    }
}
// !FUNC 0x00404fe0 END

// !FUNC 0x004063c0 BEGIN
/* 4063C0-406427 00067 */
void* __cdecl CScrollBar::CreateObject() {
    return new CScrollBar;
}
// !FUNC 0x004063c0 END

// !FUNC 0x00406430 BEGIN
/* 406430-40644E 0001E */
// Compiler-generated primary scalar deleting destructor.
// !FUNC 0x00406430 END

// !FUNC 0x00405110 BEGIN
/* 405110-4051C8 000B8 */
bool CScrollBar::HandlePageKeys(uchar key, uchar) {
    if ((viewFlags & Visible) && pressed == NoPart) {
        const uchar backward = BackwardKey();
        const uchar forward = ForwardKey();
        if (static_cast<CDSApp*>(DAT_004b3b88)->keyState[Control] & 1) {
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
/* 406770-4067C0 00050 */
void CScrollBar::OnTimer(uint) {
    uint interval = Scheduler_GetEventSlot(0)->delayMs - 30;
    if (interval < 40)
        interval = 40;
    Scheduler_SetEventDelayMs(0, interval);
    CScrollBar_SetValue(pressed == FirstArrow ? value - lineStep : value + lineStep);
}
// !FUNC 0x00406770 END

// !FUNC 0x004067c0 BEGIN
/* 4067C0-406802 00042 */
void CScrollBar::NudgeOnArrowHold(bool backwards) {
    CScrollBar_SetValue(value + (backwards ? -lineStep : lineStep));
    Scheduler_ResumeSlot(0, -1);
    Scheduler_SetEventDelayMs(0, 300);
}
// !FUNC 0x004067c0 END

// !FUNC 0x00406810 BEGIN
/* 406810-406993 00183 */
void CScrollBar::SetDragMode(Part part, const int* point) {
    switch (part) {
    case NoPart: {
        switch (pressed) {
        case FirstArrow:
            partStates &= ~0x03;
            Scheduler_SuspendSlot(0);
            break;
        case Thumb:
            partStates &= ~0x0c;
            break;
        case LastArrow:
            partStates &= ~0x30;
            Scheduler_SuspendSlot(0);
            break;
        }
        const int* cursor = static_cast<CDSApp*>(DAT_004b3b88)->mousePosition;
        if (HitTest(cursor))
            UpdateHover(cursor);
        pressed = NoPart;
        break;
    }
    case FirstArrow:
        // Q14: The first arrow records the press before the visual state.
        pressed = FirstArrow;
        partStates = (partStates & ~0x03) | 0x02;
        NudgeOnArrowHold(true);
        break;
    case PageBack:
        pressed = PageBack;
        CScrollBar_SetValue(value - pageStep);
        break;
    case Thumb:
        partStates = (partStates & ~0x0c) | 0x08;
        pressed = Thumb;
        dragOrigin.Set(point);
        break;
    case PageForward:
        pressed = PageForward;
        CScrollBar_SetValue(value + pageStep);
        break;
    case LastArrow:
        partStates = (partStates & ~0x30) | 0x20;
        pressed = LastArrow;
        NudgeOnArrowHold(false);
        break;
    }
    Invalidate(0, false);
}
// !FUNC 0x00406810 END

// !FUNC 0x004069b0 BEGIN
/* 4069B0-406A11 00061 */
bool CScrollBar::ReleasePageKeys(uchar key, uchar) {
    if (!(viewFlags & Visible))
        return false;
    if (pressed != NoPart && !mouseDown) {
        const uchar backward = BackwardKey();
        const uchar forward = ForwardKey();
        // Q14: The release checks for the two arrows are separate.
        if (key == backward && pressed == FirstArrow) {
            SetDragMode(NoPart, 0);
            return true;
        }
        if (key == forward && pressed == LastArrow) {
            SetDragMode(NoPart, 0);
            return true;
        }
    }
    return false;
}
// !FUNC 0x004069b0 END

// !FUNC 0x00407460 BEGIN
/* 407460-4074BA 0005A */
void CScrollBar::OnMouseDown(const int* point, ushort buttons) {
    if (parent->AcquireKeyboardFocus() && buttons == 1 && pressed == NoPart) {
        mouseDown = true;
        SetDragMode(HitPart(point), point);
        if (pressed != PageBack && pressed != PageForward)
            ClaimModalFocusOnPress();
    }
}
// !FUNC 0x00407460 END

// !FUNC 0x004074c0 BEGIN
/* 4074C0-4074FB 0003B */
void CScrollBar::OnMouseUp(const int*, ushort buttons) {
    if ((buttons & 1) && mouseDown && pressed != NoPart) {
        if (pressed != PageBack && pressed != PageForward)
            CDSView_OnMouseUpModalInputRefresh();
        SetDragMode(NoPart, 0);
    }
}
// !FUNC 0x004074c0 END

// !FUNC 0x00408370 BEGIN
/* 408370-40853F 001CF */
CScrollBar::CScrollBar(ViewRect area, const uint* resources) {
    IDSStorage* catalog = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    // Q14: Measure height before width, matching the original orientation test.
    const int height = area.bottomRight.y - area.topLeft.y;
    const int width = area.bottomRight.x - area.topLeft.x;
    horizontal = false;
    if (width > height)
        horizontal = true;
    if (!resources)
        resources = horizontal ? DAT_004ae5c4 : DAT_004ae5a0;
    for (int i = 0; i < ImageCount; ++i) {
        CDSObject* object = catalog->GetResource(resources[i], 0);
        if (parts[i].image)
            parts[i]->Release();
        if (object)
            parts[i].image = static_cast<IDSImage*>(object->CheckedCast(DAT_004b8268.id));
    }

    if (horizontal)
        area.bottomRight.y = area.topLeft.y + parts[FirstArrowImage]->dimensions.y;
    else
        area.bottomRight.x = area.topLeft.x + parts[FirstArrowImage]->dimensions.x;
    bounds.SetOrigin(area.topLeft);
    bounds.SetCorner(area.bottomRight.x, area.bottomRight.y);

    partStates &= 0xc0;
    minimum = maximum = value = 0;
    lineStep = 1;
    pageStep = 20;
    pressed = NoPart;
    Hide();
    EnableEvents(0x38);
    Scheduler_RegisterEventSlot(0, 0, 7);
}
// !FUNC 0x00408370 END

// !FUNC 0x00404f70 BEGIN
/* 404F70-404FD5 00065 */
int CScrollBar::CScrollBar_SetValue(int requested) {
    const int next = Clamp(requested, minimum, maximum);
    if (next != value) {
        value = next;
        Invalidate(0, false);
        IDSEventHandler::SendEventIfPresent(parent, 0x200, 7, reinterpret_cast<uint>(this), 0);
    }
    return value;
}
// !FUNC 0x00404f70 END

// !FUNC 0x004051d0 BEGIN
/* 4051D0-40523E 0006E */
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
ClassRegEntry DAT_004b3314(0x7d5, &DAT_004b3bac, CScrollBar::CreateObject);
// !FUNC 0x0047b020 END

// !FUNC 0x0047de50 BEGIN
// Compiler-generated cleanup for DAT_004b3314.
// !FUNC 0x0047de50 END

// !FUNC 0x0047b050 BEGIN
CDSInterfaceLink scrollBarUpdatedLink(&DAT_004b3314, &DAT_004b7c40,
    CastClassInterface<CScrollBar, IDSUpdated>);
// !FUNC 0x0047b050 END

// !FUNC 0x0047de60 BEGIN
// Compiler-generated cleanup for scrollBarUpdatedLink.
// !FUNC 0x0047de60 END
