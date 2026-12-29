#include "CScrollBar.h"

// !PROLOGUE BEGIN
#include "CPoemScroller.h"
#include "CDSApp.h"
// !PROLOGUE END

// !FUNC 0x00402e80 BEGIN
/* 402E80-402ED5 00055 */
void CScrollBar::DrawHorizontalTrack(CPoemScroller* image, int x, int y, int endX, int alpha) {
    image->CDSImage_DrawHorizontalLine(x, y, endX, 0xb7b7b7, alpha);
    image->CDSImage_DrawHorizontalLine(x, y + 1, endX, 0x575757, alpha);
    image->CDSImage_DrawHorizontalLine(x, y + 2, endX, 0xb7b7b7, alpha);
}
// !FUNC 0x00402e80 END

// !FUNC 0x00402ee0 BEGIN
/* 402EE0-402F35 00055 */
void CScrollBar::DrawVerticalTrack(CPoemScroller* image, int x, int y, int endY, int alpha) {
    image->CDSImage_DrawVerticalLine(x, y, endY, 0xb7b7b7, alpha);
    image->CDSImage_DrawVerticalLine(x + 1, y, endY, 0x575757, alpha);
    image->CDSImage_DrawVerticalLine(x + 2, y, endY, 0xb7b7b7, alpha);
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
void CScrollBar::CScrollBar_Render() { STUB_BODY(); }
// !FUNC 0x00403530 END

// !FUNC 0x00403860 BEGIN
/* 403860-40397C 0011C */
CScrollBar::Part CScrollBar::CScrollBar_HitTest(const CDSImage::Point&) { STUB_BODY(); return NoPart; }
// !FUNC 0x00403860 END

// !FUNC 0x00403980 BEGIN
/* 403980-403A5D 000DD */
uchar CScrollBar::CScrollBar_OnKeyDown(int*) { STUB_BODY(); return 0; }
// !FUNC 0x00403980 END

// !FUNC 0x00403a80 BEGIN
/* 403A80-403AB3 00033 */
void CScrollBar::OnMouseLeave(const int*) {
    if ((partStates & 0x03) == 0x01 || (partStates & 0x0c) == 0x04 ||
        (partStates & 0x30) == 0x10) {
        ClearHover();
        Invalidate(0, false);
    }
}
// !FUNC 0x00403a80 END

// !FUNC 0x00404790 BEGIN
/* 404790-404838 000A8 */
uchar CScrollBar::CScrollBar_ctor(uchar) { STUB_BODY(); return 0; }
// !FUNC 0x00404790 END

// !FUNC 0x00404840 BEGIN
/* 404840-404846 00006 */
char** CScrollBar::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3314);
}
// !FUNC 0x00404840 END

// !FUNC 0x00404850 BEGIN
/* 404850-404858 00008 */
uchar CScrollBar::CScrollBar_AdjustorThunk04_Dtor(uchar) { STUB_BODY(); return 0; }
// !FUNC 0x00404850 END

// !FUNC 0x00404860 BEGIN
/* 404860-404868 00008 */
uchar CScrollBar::CScrollBar_AdjustorThunk10_Dtor(uchar) { STUB_BODY(); return 0; }
// !FUNC 0x00404860 END

// !FUNC 0x00404870 BEGIN
/* 404870-404878 00008 */
uchar CScrollBar::CScrollBar_AdjustorThunk18_Dtor(uchar) { STUB_BODY(); return 0; }
// !FUNC 0x00404870 END

// !FUNC 0x00404880 BEGIN
/* 404880-404888 00008 */
uchar CScrollBar::CScrollBar_AdjustorThunk68_Dtor(uchar) { STUB_BODY(); return 0; }
// !FUNC 0x00404880 END

// !FUNC 0x00404fe0 BEGIN
/* 404FE0-40510F 0012F */
void CScrollBar::CScrollBar_dtor(int*) { STUB_BODY(); }
// !FUNC 0x00404fe0 END

// !FUNC 0x00406430 BEGIN
/* 406430-40644E 0001E */
uchar CScrollBar::CScrollBar_vDtor(uchar) { STUB_BODY(); return 0; }
// !FUNC 0x00406430 END

// !FUNC 0x00405110 BEGIN
/* 405110-4051C8 000B8 */
bool CScrollBar::HandlePageKeys(uchar key, uchar) {
    if ((viewFlags & Visible) && pressed == NoPart) {
        const uchar backward = horizontal ? 0x25 : 0x26;
        const uchar forward = horizontal ? 0x27 : 0x28;
        if (static_cast<CDSApp*>(DAT_004b3b88)->keyState[0x11] & 1) {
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
void CScrollBar::SetDragMode(Part, const CDSImage::Point*) { STUB_BODY(); }
// !FUNC 0x00406810 END

// !FUNC 0x00407460 BEGIN
/* 407460-4074BA 0005A */
void CScrollBar::CScrollBar_OnMouseDown(const CDSImage::Point&, ushort) { STUB_BODY(); }
// !FUNC 0x00407460 END

// !FUNC 0x004074c0 BEGIN
/* 4074C0-4074FB 0003B */
void CScrollBar::CScrollBar_OnMouseUp(const CDSImage::Point&, ushort) { STUB_BODY(); }
// !FUNC 0x004074c0 END

// !FUNC 0x00408370 BEGIN
/* 408370-40853F 001CF */
uchar CScrollBar::CScrollBar_BuildAt(int, int, int, int, uint*) { STUB_BODY(); return 0; }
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

