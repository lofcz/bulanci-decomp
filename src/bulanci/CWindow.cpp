#include "CWindow.h"
#include "CDSApp.h"
#include "CPoemScroller.h"
#include "_Globals.h"

static inline uchar WindowKeyState(int key) {
    return static_cast<CDSApp*>(DAT_004b3b88)->keyState[key];
}

// !FUNC 0x00403d60 BEGIN
/* 403D60-403E31 000D1 */
bool CWindow::CDSView_OnKeyDown(uchar key, bool repeat) {
    enum { Tab = 9, Enter = 13, Escape = 27, Shift = 16, Control = 17 };
    switch (key) {
    case Tab:
        if (!repeat && FocusSibling(!(WindowKeyState(Shift) & 1)))
            return true;
        break;
    case Escape:
        if (!repeat) {
            _Globals::CDSView_PostMessage_NullSafe(static_cast<IDSEventHandler*>(this), 0x100, 0x8003, 0, 0);
            return true;
        }
        break;
    }
    bool handled = CDSView::CDSView_OnKeyDown(key, repeat);
    if (!handled && key == Enter && !repeat && !(WindowKeyState(Control) & 3)) {
        _Globals::CDSView_PostMessage_NullSafe(static_cast<IDSEventHandler*>(this), 0x400, 6, 0, 0);
        return true;
    }
    return handled;
}
// !FUNC 0x00403d60 END

// !FUNC 0x004049b0 BEGIN
/* 4049B0-4049B6 00006 */
uchar* CWindow::CWindow_GetTypeDescriptor() {
    return reinterpret_cast<uchar*>(&DAT_004b335c);
}
// !FUNC 0x004049b0 END

// !FUNC 0x00405560 BEGIN
/* 405560-4055BE 0005E */
uchar CWindow::CWindow_BuildAt(int param_1, int param_2, int param_3, int param_4, uchar param_5) { STUB_BODY(); return 0; }
// !FUNC 0x00405560 END

// !FUNC 0x004055c0 BEGIN
/* 4055C0-4055FA 0003A */
void CWindow::Render() {
    CDSImage::Raster* buffer = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
    if (fillBackground)
        CPoemScroller::BlitStatic(buffer, reinterpret_cast<int*>(&screenBounds), 0xbfbfbf, 0);
    CDSView::Render();
}
// !FUNC 0x004055c0 END

// !FUNC 0x004064e0 BEGIN
/* 4064E0-40656D 0008D */
CWindow* CWindow::Create() {
    return new CWindow;
}
// !FUNC 0x004064e0 END

// !FUNC 0x0040baa0 BEGIN
/* 40BAA0-40BB31 00091 */
uchar CWindow::CWindow_ctor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040baa0 END

// !FUNC 0x0040bc10 BEGIN
/* 40BC10-40BC18 00008 */
// Deleting destructor for the user data interface.
// !FUNC 0x0040bc10 END

// !FUNC 0x0040be20 BEGIN
/* 40BE20-40BE28 00008 */
// Deleting destructor for the event handler interface.
// !FUNC 0x0040be20 END

// !FUNC 0x0040c540 BEGIN
/* 40C540-40C548 00008 */
// Deleting destructor for the streamable interface.
// !FUNC 0x0040c540 END

// !FUNC 0x0040f120 BEGIN
/* 40F120-40F13E 0001E */
// Scalar deleting destructor generated for CWindow.
// !FUNC 0x0040f120 END

// !FUNC 0x0042c660 BEGIN
/* 42C660-42C6C0 00060 */
uint CWindow::CWindow_FindNextFocusable(char param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042c660 END

// !FUNC 0x0042ccd0 BEGIN
/* 42CCD0-42CCED 0001D */
// !FUNC 0x0042ccd0 END

