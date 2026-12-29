// !PROLOGUE BEGIN
#include "_Globals.h"
#include "CRadio.h"
#include "CStaticText.h"
#include "CWindow.h"
#include "CButton.h"
#include "CScroller.h"
#include "CScrollBar.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include <string.h>
// !PROLOGUE END

uint DAT_004ae404 = 0x100af;
const wchar_t* PTR_DAT_004ae414 = L"";
uint DAT_004ae418[4] = { 0, 0xcecece, 0xadadad, 0x949494 };

// These controls share the frame tint routine. Registration order follows
// the six consecutive startup entries at 0x47f224 through 0x47f238.

static const uint radioImageKeys[5] = { 0x10079, 0x10077, 0x1007a, 0x10078, 0x1007b };
static const uint buttonImageKeys[3] = { 0x1001f, 0x1001e, 0x10020 };

// !FUNC 0x0047b080 BEGIN
ClassRegEntry radioClass(0x7d6, &DAT_004b3bac, CRadio::CreateObject);
// !FUNC 0x0047b080 END

// !FUNC 0x0047de70 BEGIN
// VC8 generates the exit callback for radioClass.
// !FUNC 0x0047de70 END

// !FUNC 0x00402f40 BEGIN
/* 402F40-402F60 00020 */
int _Globals::WidgetStateFlags_ToTintColor(ushort flags) {
    enum { Focused = 2, Disabled = 4 };
    if (flags & Disabled)
        return 0x303030;
    return (flags & Focused) ? 0x909090 : 0x858585;
}
// !FUNC 0x00402f40 END

// !FUNC 0x00407ec0 BEGIN
void* CRadio::CreateObject() {
    return new CRadio;
}
// !FUNC 0x00407ec0 END

// !FUNC 0x00403d20 BEGIN
/* 403D20-403D52 00032 */
void CRadio::SetItemEnabled(int index, bool enabled) {
    Option* item = static_cast<Option*>(options.entries[index]);
    if (enabled)
        item->flags &= ~1u;
    else
        item->flags |= 1;
    Invalidate(0, false);
}
// !FUNC 0x00403d20 END

// !FUNC 0x00402fb0 BEGIN
/* 402FB0-403009 00059 */
void CRadio::OnMouseDown(const int*, ushort buttons) {
    if (AcquireKeyboardFocus() && buttons == 1 && hovered != 0xff) {
        pressed = hovered;
        ClaimModalFocusOnPress();
        Invalidate(0, false);
        tracking = true;
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(1, 0, 14, 0, 0, true), false);
    }
}
// !FUNC 0x00402fb0 END

// !FUNC 0x00403010 BEGIN
/* 403010-403016 00006 */
uint CRadio::GetViewDataSize() {
    return 1;
}
// !FUNC 0x00403010 END

// !FUNC 0x00403020 BEGIN
/* 403020-403032 00012 */
void CRadio::OnMouseLeave(const int*) {
    hovered = 0xff;
    Invalidate(0, false);
}
// !FUNC 0x00403020 END

static inline void SetRadioIconRect(RECT& area, const RECT& bounds, int side) {
    area.left = bounds.left;
    area.top = bounds.top;
    area.right = area.left + side;
    area.bottom = area.top + side;
}

static inline void SetRadioLabelRect(RECT& area, int width, int side, const RECT& bounds) {
    area.top = bounds.top;
    area.left = bounds.left + 11 + side;
    area.right = area.left + width - side - 11;
    area.bottom = bounds.top + side;
}

// !FUNC 0x00403ac0 BEGIN
/* 403AC0-403CB6 001F6 */
void CRadio::Render() {
    int side = images[0]->dimensions.y;
    RECT icon, label;
    SetRadioIconRect(icon, screenBounds, side);
    SetRadioLabelRect(label, screenBounds.right - screenBounds.left, side, screenBounds);
    uint tint = _Globals::WidgetStateFlags_ToTintColor(viewFlags & (Focused | Disabled));
    if (tint != 0x909090) {
        for (int i = 0; i < 5; ++i)
            images[i]->opacity = static_cast<uchar>(tint);
        style.color = tint;
    }
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    CDSImage::Raster* raster = app->GetBackBuffer();
    uchar rows = static_cast<uchar>(options.size);
    for (uchar row = 0; row < rows; ++row) {
        Option* item = static_cast<Option*>(options.entries[row]);
        int state = 4;
        if (row != pressed) {
            state = 0;
            if (row == selected)
                state = 2;
            if (row == hovered)
                ++state;
        }
        if (item->flags & 1) {
            images[state]->opacity = 0x30;
            style.color = 0x303030;
        }
        raster->BlitDispatch(&icon, images[state], 0, 0);
        font.value->LayOutAndRender(
            CStaticText::DisplayText(item->label), &label, raster, &style.flags);
        if (item->flags & 1) {
            images[state]->opacity = static_cast<uchar>(tint);
            style.color = tint;
        }
        icon.top += side + 2;
        icon.bottom += side + 2;
        label.top += side + 2;
        label.bottom += side + 2;
    }
    if (tint != 0x909090) {
        for (int i = 0; i < 5; ++i)
            images[i]->opacity = 255;
        style.color = 0xffffffff;
    }
}
// !FUNC 0x00403ac0 END

// !FUNC 0x00403cc0 BEGIN
/* 403CC0-403D04 00044 */
void CRadio::SetSelected(uchar index) {
    if (index != selected) {
        selected = index;
        SendEventIfPresent(parent, 0x400, 0xce, reinterpret_cast<uint>(this), 0);
        Invalidate(0, false);
    }
}
// !FUNC 0x00403cc0 END

// !FUNC 0x00403d10 BEGIN
/* 403D10-403D20 00010 */
void CRadio::LoadViewData(const void* data) {
    SetSelected(*static_cast<const uchar*>(data));
}
// !FUNC 0x00403d10 END

// !FUNC 0x00405240 BEGIN
/* 405240-40527F 0003F */
void CRadio::OnMouseUp(const int*, ushort buttons) {
    if ((buttons & 1) && pressed != 0xff) {
        CDSView_OnMouseUpModalInputRefresh();
        tracking = false;
        if (hovered == pressed)
            SetSelected(pressed);
        Invalidate(0, false);
        pressed = 0xff;
    }
}
// !FUNC 0x00405240 END

// !FUNC 0x00407300 BEGIN
/* 407300-40739F 0009F */
CRadio::CRadio() {
}
// !FUNC 0x00407300 END

// !FUNC 0x004073a0 BEGIN
/* 4073A0-4073A6 00006 */
ClassRegEntry* CRadio::GetObjectClassTable() {
    return &radioClass;
}
// !FUNC 0x004073a0 END

// !FUNC 0x004073b0 BEGIN
/* 4073B0-4073B8 00008 */
// Generated by the virtual destructor.
// !FUNC 0x004073b0 END

// !FUNC 0x004073c0 BEGIN
/* 4073C0-4073C8 00008 */
// Generated by the virtual destructor.
// !FUNC 0x004073c0 END

// !FUNC 0x004073d0 BEGIN
/* 4073D0-4073D8 00008 */
// Generated by the virtual destructor.
// !FUNC 0x004073d0 END

// !FUNC 0x00407500 BEGIN
/* 407500-4075EA 000EA */
CRadio::~CRadio() {
    int remaining = options.size;
    while (remaining)
        delete static_cast<Option*>(options.entries[--remaining]);
    options.Clear();
}
// !FUNC 0x00407500 END

// !FUNC 0x00407f30 BEGIN
/* 407F30-407F4E 0001E */
// Generated by the virtual destructor.
// !FUNC 0x00407f30 END

// !FUNC 0x00408540 BEGIN
CRadio::CRadio(CDSImage::Point location) {
    IDSStorage* catalog = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    ViewRect& rect = reinterpret_cast<ViewRect&>(bounds);
    rect.topLeft = rect.bottomRight = location;
    style.color = ~0u;
    style.flags = 4;
    style.charSpacing = 2;
    style.lineSpacing = 0;
    CDSFont* loaded = static_cast<CDSFont*>(catalog->GetResource(DAT_004ae404, 0));
    if (font.value)
        font.value->ReleaseObject();
    font.value = loaded;
    for (int i = 0; i < 5; ++i) {
        CDSObject* object = catalog->GetResource(radioImageKeys[i], 0);
        if (images[i].image)
            images[i]->Release();
        if (object)
            images[i].image = static_cast<IDSImage*>(object->CheckedCast(DAT_004b8268.id));
    }
    hovered = pressed = selected = 0xff;
    style.colors = DAT_004ae418;
    tracking = false;
    EnableEvents(0x78);
    EnableOptions(1);
}
// !FUNC 0x00408540 END

// !FUNC 0x0040aa00 BEGIN
/* 40AA00-40AA0C 0000C */
void CRadio::SaveViewData(void* data) {
    *static_cast<uchar*>(data) = selected;
}
// !FUNC 0x0040aa00 END

// !FUNC 0x004075f0 BEGIN
void CRadio::AddOption(CDsString label, uint flags) {
    style.flags |= 0x10;
    CDSRect text(0, 0, 0, 0);
    const wchar_t* str = CStaticText::DisplayText(label);
    CDSFont* face = font.value;
    face->LayOutAndRender(str, &text, 0, &style.flags);
    style.flags &= ~0x10;
    int height = bounds.bottom - bounds.top + images[0]->dimensions.y;
    if (options.size)
        height += 2;
    int current = bounds.right - bounds.left;
    int width = images[0]->dimensions.x + text.right - text.left + 11;
    if (current > width) width = current;
    SetSize(width, height);
    Option* item = new Option;
    item->label = label;
    item->flags = flags;
    options.Insert(item, 0, true);
}
// !FUNC 0x004075f0 END

// !FUNC 0x00405280 BEGIN
/* 405280-4052D3 00053 */
uchar CRadio::HitTestRowAtPoint(const int* point) {
    if (!Contains(screenBounds, point[0], point[1]))
        return 0xff;
    int row = (point[1] - screenBounds.top) / (images[0]->dimensions.y + 2);
    if (row < 0 || row >= options.size)
        return 0xff;
    Option* item = static_cast<Option*>(options.entries[row]);
    return (item->flags & 1) ? 0xff : row;
}
// !FUNC 0x00405280 END

// !FUNC 0x00406a20 BEGIN
void CRadio::UpdateHover(const int* point) {
    uchar row = HitTestRowAtPoint(point);
    if (row != hovered) {
        hovered = row;
        Invalidate(0, false);
    }
}
// !FUNC 0x00406a20 END

// !FUNC 0x00407700 BEGIN
void CRadio::OnMouseMove(const int* point) {
    UpdateHover(point);
}

void CRadio::OnMouseEnter(const int* point) {
    UpdateHover(point);
}
// !FUNC 0x00407700 END

// !FUNC 0x0047b0b0 BEGIN
ClassRegEntry staticTextClass(0x7d7, &DAT_004b3bac, CStaticText::CreateObject);
// !FUNC 0x0047b0b0 END

// !FUNC 0x0047de80 BEGIN
// VC8 generates the cleanup for staticTextClass.
// !FUNC 0x0047de80 END

// !FUNC 0x00403040 BEGIN
/* 403040-403063 00023 */
void CStaticText::CStaticText_SetStyle(uint* colors, int count) {
    memcpy(styleColors, colors, count * sizeof(*colors));
}
// !FUNC 0x00403040 END

// !FUNC 0x00404910 BEGIN
CStaticText::CStaticText() {
    for (int i = 0; i < 4; ++i)
        styleColors[i] = ~0u;
}
// !FUNC 0x00404910 END

// !FUNC 0x00404970 BEGIN
/* 404970-404976 00006 */
ClassRegEntry* CStaticText::GetObjectClassTable() {
    return &staticTextClass;
}
// !FUNC 0x00404970 END

// !FUNC 0x00404980 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x00404980 END

// !FUNC 0x00404990 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x00404990 END

// !FUNC 0x004049a0 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x004049a0 END

// !FUNC 0x004052e0 BEGIN
CStaticText::~CStaticText() {}
// !FUNC 0x004052e0 END

// !FUNC 0x00405370 BEGIN
void CStaticText::SetLabel(CDsString text) {
    label = text;
    if (style.flags & 0x10) {
        CDSRect area = bounds;
        font.value->LayOutAndRender(DisplayText(label), &area, 0, &style.flags);
        AdaptDisplayRect(&area);
    }
    Invalidate(0, false);
}
// !FUNC 0x00405370 END

// !FUNC 0x00405440 BEGIN
void CStaticText::SetLayout(int charSpacing, int lineSpacing) {
    style.charSpacing = charSpacing;
    style.lineSpacing = lineSpacing;
    uint* flags = &style.flags;
    if (*flags & 0x10) {
        CDSRect area = bounds;
        font.value->LayOutAndRender(DisplayText(label), &area, 0, flags);
        AdaptDisplayRect(&area);
    } else {
        Invalidate(0, false);
    }
}
// !FUNC 0x00405440 END

// !FUNC 0x004054d0 BEGIN
void CStaticText::Render() {
    if (!customColor) {
        style.color = 0x909090;
        if (viewFlags & Disabled)
            style.color = 0x303030;
    }
    RECT area = screenBounds;
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    CDSImage::Raster* surface = app->GetBackBuffer();
    font.value->LayOutAndRender(DisplayText(label), &area, surface, &style.flags);
    style.color = ~0u;
}
// !FUNC 0x004054d0 END

// !FUNC 0x00406450 BEGIN
void* __cdecl CStaticText::CreateObject() {
    return new CStaticText;
}
// !FUNC 0x00406450 END

// !FUNC 0x004064c0 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x004064c0 END

// !FUNC 0x00406a50 BEGIN
CStaticText::CStaticText(CDSImage::Point origin, CDsString text, uint charSpacing, uint fontId) {
    for (int i = 0; i < 4; ++i)
        styleColors[i] = ~0u;
    style.color = ~0u;
    style.colors = styleColors;
    uint* flags = &style.flags;
    *flags = TextStyle::Fit;
    style.charSpacing = charSpacing;
    style.lineSpacing = 0;
    label = text;
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    CDSFont* loaded = static_cast<CDSFont*>(app->resources->GetResource(fontId, 0));
    if (font.value)
        font.value->ReleaseObject();
    font.value = loaded;
    bounds.SetOrigin(origin);
    font.value->LayOutAndRender(DisplayText(label), &bounds, 0, flags);
    customColor = false;
    CStaticText_SetStyle(DAT_004ae418, 4);
}
// !FUNC 0x00406a50 END

// !FUNC 0x00406ba0 BEGIN
CStaticText::CStaticText(ViewRect area, CDsString text, int charSpacing, int options, uint fontId) {
    uint* colors = styleColors;
    for (int i = 0; i < 4; ++i)
        colors[i] = ~0u;
    style.color = ~0u;
    style.flags = options & ~TextStyle::Fit;
    style.colors = colors;
    style.SetSpacing(charSpacing, 0);
    label = text;
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    CDSFont* loaded = static_cast<CDSFont*>(app->resources->GetResource(fontId, 0));
    if (font.value)
        font.value->ReleaseObject();
    font.value = loaded;
    area.CopyTo(bounds);
    customColor = false;
    CStaticText_SetStyle(DAT_004ae418, 4);
}
// !FUNC 0x00406ba0 END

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
            IDSEventHandler::PostEventIfPresent(static_cast<IDSEventHandler*>(this), 0x100, 0x8003, 0, 0);
            return true;
        }
        break;
    }
    bool handled = CDSView::CDSView_OnKeyDown(key, repeat);
    if (!handled && key == Enter && !repeat && !(WindowKeyState(Control) & 3)) {
        IDSEventHandler::PostEventIfPresent(static_cast<IDSEventHandler*>(this), 0x400, 6, 0, 0);
        return true;
    }
    return handled;
}
// !FUNC 0x00403d60 END

// !FUNC 0x004049b0 BEGIN
/* 4049B0-4049B6 00006 */
ClassRegEntry* CWindow::GetObjectClassTable() {
    return &DAT_004b335c;
}
// !FUNC 0x004049b0 END

static inline void Inset(RECT& area, int border) {
    // Move the origin, then reduce the dimensions by both borders.
    area.left += border;
    area.top += border;
    area.right += border;
    area.bottom += border;
    area.right -= 2 * border;
    area.bottom -= 2 * border;
}

// !FUNC 0x00404e80 BEGIN
/* 404E80-404F6C 000EC */
void DrawFrame(IDSImage* buffer, const RECT& bounds, int alpha, uint fill) {
    RECT area = bounds;
    buffer->DrawRectOutline(&area, 0xb7b7b7, alpha);
    Inset(area, 1);
    buffer->DrawRectOutline(&area, 0x575757, alpha);
    Inset(area, 1);
    buffer->DrawRectOutline(&area, 0xb7b7b7, alpha);
    if (fill != 0xffffffff) {
        Inset(area, 1);
        buffer->FillRect(&area, fill, alpha);
    }
}
// !FUNC 0x00404e80 END

static inline void CopyWindowBounds(RECT& bounds, const ViewRect& rect) {
    bounds.left = rect.topLeft.x;
    bounds.top = rect.topLeft.y;
    bounds.right = rect.bottomRight.x;
    bounds.bottom = rect.bottomRight.y;
}

// !FUNC 0x00405560 BEGIN
/* 405560-4055BE 0005E */
CWindow::CWindow(ViewRect rect, bool paintBackground) {
    CopyWindowBounds(bounds, rect);
    fillBackground = paintBackground;
    EnableEvents(0x77f);
    EnableOptions(1);
}
// !FUNC 0x00405560 END

// !FUNC 0x004055c0 BEGIN
/* 4055C0-4055FA 0003A */
void CWindow::Render() {
    CDSImage::Raster* buffer = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
    if (fillBackground)
        DrawFrame(buffer, screenBounds, 0xbfbfbf, 0);
    CDSView::Render();
}
// !FUNC 0x004055c0 END

// !FUNC 0x004064e0 BEGIN
/* 4064E0-40656D 0008D */
void* __cdecl CWindow::Create() {
    return new CWindow;
}
// !FUNC 0x004064e0 END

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

// !FUNC 0x0042ccd0 BEGIN
/* 42CCD0-42CCED 0001D */
bool CWindow::FocusSibling(bool forward) {
    CDSView* target = FindNextFocusable(forward);
    if (target)
        return target->AcquireKeyboardFocus();
    return true;
}
// !FUNC 0x0042ccd0 END

// !FUNC 0x00401910 BEGIN
// Generated by VC8 for the implicit virtual destructor.
// !FUNC 0x00401910 END

// !FUNC 0x0047b0e0 BEGIN
ClassRegEntry DAT_004b335c(0x7d8, &DAT_004b3bac, CWindow::Create);
// !FUNC 0x0047b0e0 END

// !FUNC 0x0047de90 BEGIN
// Compiler-generated cleanup for DAT_004b335c.
// !FUNC 0x0047de90 END

// !FUNC 0x0047b110 BEGIN
ClassRegEntry buttonClass(0x7da, &DAT_004b3bac, CButton::CreateObject);
// !FUNC 0x0047b110 END

// !FUNC 0x0047dea0 BEGIN
// VC8 generates the cleanup for buttonClass.
// !FUNC 0x0047dea0 END

void CButton::OnMouseEnter(const int*) {
    Invalidate(0, false);
}

void CButton::OnMouseLeave(const int*) {
    Invalidate(0, false);
}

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
            IDSEventHandler::PostEventIfPresent(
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
        IDSEventHandler::PostEventIfPresent(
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
        IDSEventHandler::PostEventIfPresent(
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
ClassRegEntry* CButton::GetObjectClassTable() {
    return &buttonClass;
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
CButton::CButton(CDSImage::Point location, CDsString caption, ushort commandId,
                 bool focus, int sound, void* context) {
    IDSStorage* catalog = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    const uint* ids = static_cast<const uint*>(context);
    if (!ids)
        ids = buttonImageKeys;
    for (int i = 0; i < 3; ++i)
        images[i].AssignResource(catalog->GetResource(ids[i], 0));
    CDSFont* loaded = static_cast<CDSFont*>(catalog->GetResource(0x100ae, 0));
    if (font.value)
        font.value->ReleaseObject();
    font.value = loaded;
    style.color = ~0u;
    style.flags = 5;
    style.SetSpacing(1, 0);
    style.colors = DAT_004ae418;
    bounds.SetOrigin(location);
    bounds.SetSize(CDSImage::Point(images[0]->dimensions.x, images[0]->dimensions.y));
    label = caption;
    command = commandId;
    activateOnFocus = focus;
    pressed = false;
    clickSound = sound;
    EnableEvents(0x239);
    EnableOptions(1);
}
// !FUNC 0x004087f0 END

// !FUNC 0x00403120 BEGIN
/* 403120-403146 00026 */
void CScroller::OnTimer(uint) {
    Invalidate(0, false);
    scrollCount = 0;
    Scheduler_SuspendSlot(0);
}
// !FUNC 0x00403120 END

// !FUNC 0x004033d0 BEGIN
CScroller::CScroller()
    : horizontal(0), vertical(0) {}
// !FUNC 0x004033d0 END

// !FUNC 0x00403470 BEGIN
ClassRegEntry* CScroller::GetObjectClassTable() {
    return &DAT_004b3384;
}
// !FUNC 0x00403470 END

// !FUNC 0x00403480 BEGIN
// Generated by VC8 for the scroller destructor.
// !FUNC 0x00403480 END

// !FUNC 0x00403490 BEGIN
// Generated by VC8 for the scroller destructor.
// !FUNC 0x00403490 END

// !FUNC 0x004034b0 BEGIN
// Generated by VC8 for the scroller destructor.
// !FUNC 0x004034b0 END

// !FUNC 0x004034c0 BEGIN
// Generated by VC8 for the scroller destructor.
// !FUNC 0x004034c0 END

// !FUNC 0x004034e0 BEGIN
// Generated by VC8 for the scroller destructor.
// !FUNC 0x004034e0 END

// !FUNC 0x004040c0 BEGIN
/* 4040C0-4040F6 00036 */
void CScroller::ResetScrollSchedulerSlot() {
    if (Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended)
        Scheduler_ResumeSlot(0, -1);
    Scheduler_SetEventLastFireMs(0, -1);
    ++scrollCount;
}
// !FUNC 0x004040c0 END

// !FUNC 0x00404110 BEGIN
void CScroller::OnEvent(ushort eventId, uint sender, uint data) {
    CDSView::OnEvent(eventId, sender, data);
    if (eventId == 7) {
        if (sender == reinterpret_cast<uint>(horizontal)) {
            scroll.x = horizontal->value;
            ResetScrollSchedulerSlot();
        } else if (sender == reinterpret_cast<uint>(vertical)) {
            scroll.y = vertical->value;
            ResetScrollSchedulerSlot();
        }
    }
}
// !FUNC 0x00404110 END

// !FUNC 0x00404be0 BEGIN
/* 404BE0-404C47 00067 */
void* __cdecl CScroller::CreateObject() {
    return new CScroller;
}
// !FUNC 0x00404be0 END

// !FUNC 0x00404de0 BEGIN
// Generated by VC8 for the inherited interface.
// !FUNC 0x00404de0 END

// !FUNC 0x004057c0 BEGIN
/* 4057C0-4058E3 00123 */
void CScroller::Render() {
    CDSView::Render();
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    IDSImage* surface = app->GetBackBuffer();
    DrawFrame(surface, screenBounds, _Globals::WidgetStateFlags_ToTintColor(viewFlags & (Focused | Disabled)), -1);

    CDSRect area(0, 0, 0, 0);
    GetContentRect(&area);
    CDSRect visible = area;
    CDSRect previous(0, 0, 0, 0);
    previous = surface->clip;
    visible.Intersect(previous);
    if (!visible.IsEmpty()) {
        surface->SetClip(visible);
        RenderContent(area);
        surface->SetClip(previous);
    }
}
// !FUNC 0x004057c0 END

// !FUNC 0x00405930 BEGIN
/* 405930-40596E 0003E */
bool CScroller::CDSView_OnKeyDown(uchar key, bool repeat) {
    if (horizontal->HandlePageKeys(key, repeat))
        return true;
    if (vertical->HandlePageKeys(key, repeat))
        return true;
    return false;
}
// !FUNC 0x00405930 END

// !FUNC 0x00405af0 BEGIN
/* 405AF0-405B0C 0001C */
void CScroller::CDSView_SetRect(CDSRect* rect) {
    CDSView::CDSView_SetRect(rect);
    UpdateScrollbars(bounds);
}
// !FUNC 0x00405af0 END

// !FUNC 0x00406cc0 BEGIN
/* 406CC0-406CFE 0003E */
bool CScroller::CDSView_OnKeyUp(uchar key, bool repeat) {
    if (horizontal->ReleasePageKeys(key, repeat))
        return true;
    if (vertical->ReleasePageKeys(key, repeat))
        return true;
    return false;
}
// !FUNC 0x00406cc0 END

// !FUNC 0x004089c0 BEGIN
/* 4089C0-408BF2 00232 */
CScroller::CScroller(ViewRect area)
{
    bounds.SetOrigin(area.topLeft);
    bounds.SetCorner(area.bottomRight.x, area.bottomRight.y);
    area.bottomRight.x = area.topLeft.x + 10;
    vertical = new CScrollBar(area, 0);
    const CDSRect& frame = GetBounds();
    area.topLeft = CDSImage::Point(frame.left, frame.top);
    area.bottomRight = CDSImage::Point(frame.right, frame.bottom);
    area.bottomRight.y = area.topLeft.y + 10;
    horizontal = new CScrollBar(area, 0);

    int barHeight = CScrollBar::Height(horizontal->GetBounds());
    int barWidth = CScrollBar::Width(vertical->GetBounds());
    vertical->SetPosition(CScrollBar::Width(GetBounds()) - barWidth - 3, 3);
    vertical->GrowBy(0, -6 - barHeight);
    vertical->anchors = 13;
    horizontal->SetPosition(3, CScrollBar::Height(GetBounds()) - barHeight - 3);
    horizontal->GrowBy(-6 - barWidth, 0);
    horizontal->anchors = 14;
    CDSView_AddChild(vertical, 0);
    CDSView_AddChild(horizontal, 0);

    scroll = CDSImage::Point(0, 0);
    EnableEvents(0x23b);
    EnableOptions(Focusable);
    Scheduler_RegisterEventSlot(0, 200, EventSlot::Suspended | EventSlot::Repeat);
    scrollCount = 0;
}
// !FUNC 0x004089c0 END

// !FUNC 0x004229a0 BEGIN
/* 4229A0-4229A8 00008 */
    // ReleaseObject adjustment for IDSUpdated.
// !FUNC 0x004229a0 END

// !FUNC 0x00402e20 BEGIN
// Generated by VC8 for the scroller destructor.
// !FUNC 0x00402e20 END

// !FUNC 0x00405970 BEGIN
void CScroller::UpdateScrollbars(const RECT& area) {
    const RECT& bar = vertical->bounds;
    int thickness = bar.right - bar.left;
    int viewWidth = bounds.right - bounds.left;
    int viewHeight = bounds.bottom - bounds.top;
    int availableWidth = area.right - area.left - 6;
    int availableHeight = area.bottom - area.top - 6;
    bool needX, needY;
    for (int pass = 0; pass < 2; ++pass) {
        needX = extent.x > availableWidth;
        needY = extent.y > availableHeight;
        availableWidth = area.right - (needY ? thickness : 0) - area.left - 6;
        availableHeight = area.bottom - (needX ? thickness : 0) - area.top - 6;
    }
    horizontal->CScrollBar_SetScrollRange(0, needX ? extent.x - availableWidth : 0);
    horizontal->SetSize(needY ? viewWidth - thickness - 6 : viewWidth - 6, thickness);
    vertical->CScrollBar_SetScrollRange(0, needY ? extent.y - availableHeight : 0);
    vertical->SetSize(thickness, needX ? viewHeight - thickness - 6 : viewHeight - 6);
    CDSImage::Point offset;
    offset.y = vertical->value;
    offset.x = horizontal->value;
    scroll = offset;
}
// !FUNC 0x00405970 END

// !FUNC 0x0047b140 BEGIN
ClassRegEntry DAT_004b3384(0x7db, &DAT_004b3bac, CScroller::CreateObject);
// !FUNC 0x0047b140 END

// !FUNC 0x0047deb0 BEGIN
// Compiler-generated cleanup for DAT_004b3384.
// !FUNC 0x0047deb0 END

// !FUNC 0x0047b170 BEGIN
CDSInterfaceLink scrollerUpdatedLink(&DAT_004b3384, &DAT_004b7c40,
    CastClassInterface<CScroller, IDSUpdated>);
// !FUNC 0x0047b170 END

// !FUNC 0x0047dec0 BEGIN
// Compiler-generated cleanup for scrollerUpdatedLink.
// !FUNC 0x0047dec0 END

CDSObject* CScroller::GetOwner() {
    return this;
}

void CScroller::ReleaseObject() {
    delete this;
}
