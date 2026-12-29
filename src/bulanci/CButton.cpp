#include "CButton.h"
#include "CDSApp.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CWindow.h"
#include "_Globals.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047b110 BEGIN
ClassRegEntry buttonClass(0x7da, reinterpret_cast<ClassRegEntry*>(&DAT_004b3bac), CButton::CreateObject);
// !FUNC 0x0047b110 END

// !FUNC 0x0047dea0 BEGIN
// VC8 generates the cleanup for buttonClass.
// !FUNC 0x0047dea0 END

// !FUNC 0x004030b0 BEGIN
/* 4030B0-4030DA 0002A */
void CButton::PlayClickSound() {
    if (clickSound != -1) {
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(1, 0, clickSound, 0, 0, true), false);
    }
}
// !FUNC 0x004030b0 END

// !FUNC 0x004030e0 BEGIN
/* 4030E0-40311A 0003A */
void CButton::OnMouseDown(const int*, ushort buttons) {
    if (buttons == 1 && AcquireKeyboardFocus()) {
        pressed = true;
        PlayClickSound();
        ClaimModalFocusOnPress();
        Invalidate(0, false);
    }
}
// !FUNC 0x004030e0 END

// !FUNC 0x00403f20 BEGIN
/* 403F20-403F8A 0006A */
void CButton::OnMouseUp(const int* point, ushort buttons) {
    if ((buttons & 1) && pressed) {
        pressed = false;
        CDSView_OnMouseUpModalInputRefresh();
        Invalidate(0, false);
        if (HitTest(point))
            _Globals::CDSView_PostMessage_NullSafe(
                static_cast<IDSEventHandler*>(parent), 0x100, command, 0, 0);
    }
}
// !FUNC 0x00403f20 END

// !FUNC 0x00403f90 BEGIN
/* 403F90-404058 including the key dispatch tables */
bool CButton::CDSView_OnKeyDown(uchar key, bool repeat) {
    if (pressed || repeat || (static_cast<CDSApp*>(DAT_004b3b88)->keyState[0x11] & 3))
        return false;
    switch (key) {
    case 13:
        _Globals::CDSView_PostMessage_NullSafe(
            static_cast<IDSEventHandler*>(parent), 0x100, command, 0, 0);
        PlayClickSound();
        return true;
    case 37:
    case 38:
        static_cast<CWindow*>(parent)->FocusSibling(false);
        return true;
    case 39:
    case 40:
        static_cast<CWindow*>(parent)->FocusSibling(true);
        return true;
    }
    return false;
}
// !FUNC 0x00403f90 END

// !FUNC 0x00404060 BEGIN
/* 404060-4040B9 00059 */
void CButton::OnEvent(ushort message, uint, uint) {
    if (!pressed && message == 6 && activateOnFocus &&
        (viewFlags & (Visible | Disabled)) == Visible) {
        _Globals::CDSView_PostMessage_NullSafe(
            static_cast<IDSEventHandler*>(parent), 0x100, command, 0, 0);
        PlayClickSound();
    }
}
// !FUNC 0x00404060 END

// !FUNC 0x00404b10 BEGIN
CButton::CButton() {}
// !FUNC 0x00404b10 END

// !FUNC 0x00404ba0 BEGIN
/* 404BA0-404BA6 00006 */
char** CButton::GetObjectClassTable() {
    return reinterpret_cast<char**>(&buttonClass);
}

// !FUNC 0x00404ba0 END

// !FUNC 0x00404bb0 BEGIN
// !FUNC 0x00404bb0 END

// !FUNC 0x00404bc0 BEGIN
// !FUNC 0x00404bc0 END

// !FUNC 0x00404bd0 BEGIN
// !FUNC 0x00404bd0 END

// !FUNC 0x00405600 BEGIN
CButton::~CButton() {}
// !FUNC 0x00405600 END

// !FUNC 0x004056b0 BEGIN
void CButton::Render() {
    int color = _Globals::WidgetStateFlags_ToTintColor(viewFlags & (Focused | Disabled));
    if (color != 0x909090) {
        images[0]->opacity = uchar(color);
        images[1]->opacity = uchar(color);
        images[2]->opacity = uchar(color);
        style.color = color;
    }

    int state = 0;
    if (pressed)
        state = 2;
    else if (viewFlags & MouseOver)
        state = 1;

    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    CDSImage::Raster* surface = app->GetBackBuffer();
    surface->BlitDispatch(&screenBounds, images[state].image, 0, 0);
    RECT area = screenBounds;
    if (pressed) {
        ++area.top;
        ++area.bottom;
    }
    font.value->LayOutAndRender(CStaticText::DisplayText(label), &area, surface, &style.flags);

    if (color != 0x909090) {
        images[0]->opacity = 255;
        images[1]->opacity = 255;
        images[2]->opacity = 255;
        style.color = ~0u;
    }
}
// !FUNC 0x004056b0 END

// !FUNC 0x00406600 BEGIN
void* __cdecl CButton::CreateObject() {
    return new CButton;
}
// !FUNC 0x00406600 END

// !FUNC 0x00406670 BEGIN
// !FUNC 0x00406670 END

// !FUNC 0x004087f0 BEGIN
/* 4087F0-4089BC 001CC */
// !FUNC 0x004087f0 END

