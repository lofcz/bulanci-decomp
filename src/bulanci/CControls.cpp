// !PROLOGUE BEGIN
#include "_Globals.h"
#include "CRadio.h"
#include "CStaticText.h"
#include "CWindow.h"
#include "CButton.h"
#include "CScroller.h"
#include "CScrollBar.h"
#include "CListViewer.h"
#include "CItemInfo.h"
#include "CListBoxItem.h"
#include "CListBox.h"
#include "CEdit.h"
#include "CNumEdit.h"
#include "CDSFont.h"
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
// the thirteen consecutive startup entries at 0x47f224 through 0x47f254.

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

// !FUNC 0x00404100 BEGIN
/* 404100-404110 00010 */
int CScroller::GetScrollbarThickness() {
    const RECT& track = horizontal->bounds;
    return track.bottom - track.top;
}
// !FUNC 0x00404100 END

// !FUNC 0x00404180 BEGIN
/* 404180-4041D5 00055 */
void CScroller::GetContentRect(CDSRect* rect) {
    rect->SetOrigin(screenBounds.left + 3, screenBounds.top + 3);
    rect->BottomRight().Set(screenBounds.right - 3, screenBounds.bottom - 3);
    int thickness = GetScrollbarThickness();
    if (horizontal->viewFlags & Visible)
        rect->bottom -= thickness;
    if (vertical->viewFlags & Visible)
        rect->right -= thickness;
}
// !FUNC 0x00404180 END

// !FUNC 0x004041e0 BEGIN
/* 4041E0-404232 00052 */
void CListViewer::CListViewer_GetContentAreaSize(ContentSize* size) {
    int clientHeight = bounds.bottom - bounds.top;
    size->width = bounds.right - bounds.left;
    size->height = clientHeight;
    size->width -= 6;
    size->height -= 6;
    int thickness = GetScrollbarThickness();
    if (horizontal->viewFlags & Visible)
        size->height -= thickness;
    if (vertical->viewFlags & Visible)
        size->width -= thickness;
}
// !FUNC 0x004041e0 END

// !FUNC 0x00404240 BEGIN
/* 404240-404289 00049 */
void CListViewer::GetVisibleRect(CDSRect* rect) {
    ContentSize client;
    CListViewer_GetContentAreaSize(&client);
    rect->SetOrigin(scroll);
    rect->BottomRight().Set(rect->left + client.width, rect->top + client.height);
}
// !FUNC 0x00404240 END

// !FUNC 0x00404290 BEGIN
/* 404290-404318 00088 */
void CListViewer::CListViewer_IndexToItemRect(int index, RECT* rect) {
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

// !FUNC 0x00404390 BEGIN
/* 404390-4044E3 00153 */
void CListViewer::UpdateContentSize(const RECT& area) {
    if (!items.size) {
        extent.Set(0, 0);
        return;
    }

    int availableWidth = area.right - area.left;
    int availableHeight = area.bottom - area.top;
    int thickness = GetScrollbarThickness();
    bool clipped = false;
    uint byColumn = layoutFlags & ByColumn;
    int withBar, perLine;
    if (byColumn) {
        withBar = (availableHeight - thickness - 2) / itemSize.y;
        perLine = (availableHeight - 2) / itemSize.y;
    } else {
        withBar = (availableWidth - thickness - 2) / itemSize.x;
        perLine = (availableWidth - 2) / itemSize.x;
    }
    if (!withBar)
        withBar = 1;
    if (!perLine) {
        perLine = 1;
        clipped = true;
    }
    if (withBar != perLine) {
        int lines = (items.size + perLine - 1) / perLine;
        if (byColumn) {
            availableWidth -= 2;
            if (clipped)
                availableWidth -= thickness;
            if (itemSize.x * lines > availableWidth)
                perLine = withBar;
        } else {
            availableHeight -= 2;
            if (clipped)
                availableHeight -= thickness;
            if (itemSize.y * lines > availableHeight)
                perLine = withBar;
        }
    }
    int lines = (items.size + perLine - 1) / perLine;
    if (byColumn) {
        extent.y = perLine;
        extent.x = lines;
    } else {
        extent.x = perLine;
        extent.y = lines;
    }
    extent.x *= itemSize.x;
    extent.y *= itemSize.y;
}
// !FUNC 0x00404390 END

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

// !FUNC 0x00405b10 BEGIN
/* 405B10-405B30 00020 */
void CListViewer::SetItemSize(int width, int height) {
    itemSize.Set(width, height);
    UpdateContentSize(bounds);
}
// !FUNC 0x00405b10 END

// !FUNC 0x00405b30 BEGIN
/* 405B30-405BB5 00085 */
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
    return index >= 0 && index < items.size ? static_cast<Item*>(items.entries[index]) : 0;
}
// !FUNC 0x00405b30 END

// !FUNC 0x00405bc0 BEGIN
/* 405BC0-405BE7 00027 */
void CListViewer::ReindexItemsFrom(int index) {
    int count = items.size;
    for (; index < count; ++index)
        static_cast<Item*>(items.entries[index])->index = index;
}
// !FUNC 0x00405bc0 END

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
    extent.Set(0, 0);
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
void CListViewer::CDSView_SetRect(CDSRect* rect) {
    UpdateContentSize(*rect);
    CScroller::CDSView_SetRect(rect);
}
// !FUNC 0x00405dd0 END

// !FUNC 0x00405df0 BEGIN
/* 405DF0-405E04 00014 */
CListViewer::Item* CListViewer::FirstVisibleItem() {
    return HitTestItem(scroll.x, scroll.y);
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
    return rect.Overlaps(visible) ? static_cast<Item*>(items.entries[next]) : 0;
}
// !FUNC 0x00405e10 END

// !FUNC 0x00406d00 BEGIN
/* 406D00-406EB0 001B0 */
void CListViewer::RenderContent(const RECT& area) {
    int tint = _Globals::WidgetStateFlags_ToTintColor(viewFlags & (Focused | Disabled));
    ItemRect rect, visible;
    CDSRect previous(0, 0, 0, 0);
    IDSImage* surface = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
    GetContentRect(&rect);
    if (tint == 0xffffff)
        tint = 0xa0a0a0;
    surface->FillRect(&rect, 0, tint);

    Item* item = FirstVisibleItem();
    previous = surface->clip;
    while (item) {
        CListViewer_IndexToItemRect(item->index, &rect);
        rect.Offset(area.left - scroll.x, area.top - scroll.y);
        visible = rect;
        visible.Intersect(previous);
        if (!visible.IsEmpty()) {
            surface->SetClip(visible);
            RenderItem(rect, item);
        }
        item = NextVisibleItem(item);
    }
    surface->SetClip(previous);
}
// !FUNC 0x00406d00 END

// !FUNC 0x00407710 BEGIN
/* 407710-40775F 0004F */
void CListViewer::InsertItemAt(CItemInfo* item, int index) {
    if (index == -1)
        index = items.size;
    items.InsertAt(item, index);
    ReindexItemsFrom(index);
    UpdateContentSize(bounds);
    UpdateScrollbars(bounds);
    Invalidate(0, false);
}
// !FUNC 0x00407710 END

// !FUNC 0x00407f50 BEGIN
/* 407F50-407FC1 00071 */
CListViewer::CListViewer() {}
// !FUNC 0x00407f50 END

// !FUNC 0x00407fd0 BEGIN
/* 407FD0-407FD6 00006 */
ClassRegEntry* CListViewer::GetObjectClassTable() {
    return &DAT_004b33a4;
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
        Item* item = HitTestItem(location.x, location.y);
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
CListViewer::CListViewer(ViewRect area, CDSImage::Point size, uint flags) : CScroller(area) {
    itemSize = size;
    layoutFlags = flags;
    UpdateContentSize(bounds);
}
// !FUNC 0x00408c00 END

// !FUNC 0x004082c0 BEGIN
/* 4082C0-408327 00067 */
void* __cdecl CListViewer::CreateObject() {
    return new CListViewer;
}
// !FUNC 0x004082c0 END

// !FUNC 0x0047b1a0 BEGIN
ClassRegEntry DAT_004b33a4(0x7dc, &DAT_004b3384, CListViewer::CreateObject);
// !FUNC 0x0047b1a0 END

// !FUNC 0x0047ded0 BEGIN
// Compiler-generated cleanup for DAT_004b33a4.
// !FUNC 0x0047ded0 END

// !FUNC 0x0047b1d0 BEGIN
ClassRegEntry DAT_004b33b8(0x7dd, &DAT_004b7bfc, CItemInfo::CreateObject);
// !FUNC 0x0047b1d0 END

// !FUNC 0x0047dee0 BEGIN
// VC8 generates the exit callback for DAT_004b33b8.
// !FUNC 0x0047dee0 END

// !FUNC 0x00403500 BEGIN
/* 403500-403506 00006 */
ClassRegEntry* CItemInfo::GetObjectClassTable() {
    return &DAT_004b33b8;
}
// !FUNC 0x00403500 END

// !FUNC 0x00434b10 BEGIN
/* 434B10-434B13 00003 */
CItemInfo* CItemInfo::GetItem() {
    return this;
}
// !FUNC 0x00434b10 END

// !FUNC 0x00404c50 BEGIN
/* 404C50-404C70 00020 */
void* CItemInfo::CreateObject() {
    return new CItemInfo;
}
// !FUNC 0x00404c50 END

// !FUNC 0x0047b200 BEGIN
ClassRegEntry listBoxItemClass(0x7de, &DAT_004b33b8, CListBoxItem::CreateObject);
// !FUNC 0x0047b200 END

// !FUNC 0x0047def0 BEGIN
// Compiler-generated cleanup for listBoxItemClass.
// !FUNC 0x0047def0 END

// !FUNC 0x00404c70 BEGIN
/* 404C70-404C76 00006 */
ClassRegEntry* CListBoxItem::GetObjectClassTable() { return &listBoxItemClass; }
// !FUNC 0x00404c70 END

// !FUNC 0x00404cb0 BEGIN
/* 404CB0-404D06 00056 */
// Generated by VC8 for the implicit virtual destructor.
// !FUNC 0x00404cb0 END

// !FUNC 0x004066c0 BEGIN
/* 4066C0-4066DE 0001E */
// Generated by VC8 for the implicit virtual destructor.
// !FUNC 0x004066c0 END

// !FUNC 0x0040b640 BEGIN
/* 40B640-40B6C9 00089 */
CListBoxItem::CListBoxItem(CDsString label)
    : CItemInfo(), text(label) {}
// !FUNC 0x0040b640 END

// !FUNC 0x0040b6d0 BEGIN
/* 40B6D0-40B759 00089 */
CListBoxItem::CListBoxItem(CDsString label, uint value)
    : CItemInfo(value), text(label) {}
// !FUNC 0x0040b6d0 END

// !FUNC 0x00404c80 BEGIN
/* 404C80-404CA6 00026 */
CDsString CListBoxItem::GetItemText() const {
    return text;
}
// !FUNC 0x00404c80 END

// !FUNC 0x00406690 BEGIN
/* 406690-4066B3 00023 */
void* CListBoxItem::CreateObject() {
    return new CListBoxItem;
}
// !FUNC 0x00406690 END

// !FUNC 0x00405fc0 BEGIN
/* 405FC0-40604D 0008D */
void CListBox::RenderItem(const RECT& bounds, const CItemInfo* entry) {
    const CListBoxItem* item = static_cast<const CListBoxItem*>(entry);
    if (!(item->Flags() & 1))
        style.color = 0x858585;
    RECT area = bounds;
    area.left += 2;
    area.right -= 2;
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    CDSImage::Raster* raster = app->GetBackBuffer();
    const wchar_t* text = item->Text() ? item->Text() : PTR_DAT_004ae414;
    Font()->LayOutAndRender(text, &area, raster, &style.flags);
    style.color = 0xffffffff;
}
// !FUNC 0x00405fc0 END

// !FUNC 0x00408200 BEGIN
/* 408200-408283 00083 */
CListBox::~CListBox() {}
// !FUNC 0x00408200 END

// !FUNC 0x00408290 BEGIN
/* 408290-408296 00006 */
ClassRegEntry* CListBox::GetObjectClassTable() {
    return &DAT_004b33e0;
}
// !FUNC 0x00408290 END

// !FUNC 0x004082a0 BEGIN
// Generated by the virtual destructor.
// !FUNC 0x004082a0 END
// !FUNC 0x004082b0 BEGIN
// Generated by the virtual destructor.
// !FUNC 0x004082b0 END
// !FUNC 0x0040b130 BEGIN
// Generated by the virtual destructor.
// !FUNC 0x0040b130 END
// !FUNC 0x0040d0a0 BEGIN
// Generated by the virtual destructor.
// !FUNC 0x0040d0a0 END
// !FUNC 0x00408350 BEGIN
/* 408350-40836E 0001E */
// Generated by the virtual destructor.
// !FUNC 0x00408350 END

// !FUNC 0x00408df0 BEGIN
/* 408DF0-408E93 000A3 */
void* __cdecl CListBox::Create() {
    return new CListBox;
}
// !FUNC 0x00408df0 END

// !FUNC 0x00408cc0 BEGIN
CListBox::CListBox(ViewRect bounds, int itemWidth, uint layoutFlags)
    : CListViewer(bounds, CDSImage::Point(itemWidth, 15), layoutFlags) {
    CDSObject* resource = static_cast<CDSApp*>(DAT_004b3b88)->resources->GetResource(0x100af, 0);
    if (font.value)
        font.value->ReleaseObject();
    font.value = static_cast<CDSFont*>(resource);
    style.color = 0xffffffff;
    style.flags = 4;
    style.charSpacing = 1;
    style.lineSpacing = 0;
    style.colors = DAT_004ae418;
}
// !FUNC 0x00408cc0 END

// !FUNC 0x0047b230 BEGIN
ClassRegEntry DAT_004b33e0(0x7df, &DAT_004b33a4, CListBox::Create);
// !FUNC 0x0047b230 END

// !FUNC 0x0047df00 BEGIN
// Compiler-generated cleanup for DAT_004b33e0.
// !FUNC 0x0047df00 END

// !FUNC 0x00403150 BEGIN
/* 403150-40316C 0001C */
void CEdit::OnTimer(uint) {
    showCaret = !showCaret;
    Invalidate(0, false);
}
// !FUNC 0x00403150 END

// !FUNC 0x00403170 BEGIN
/* 403170-403183 00013 */
void CEdit::SaveViewData(void* data) {
    *static_cast<CDsString*>(data) = text;
}
// !FUNC 0x00403170 END

// !FUNC 0x00403190 BEGIN
/* 403190-403196 00006 */
uint CEdit::GetViewDataSize() { return sizeof(CDsString); }
// !FUNC 0x00403190 END

// !FUNC 0x00404530 BEGIN
/* 404530-40454B 0001B */
uint CEdit::MeasureCharWidth(uchar character) {
    CDSFont* face = static_cast<CDSFont*>(font.value);
    return face->GetCharWidth(character, reinterpret_cast<uchar*>(&style));
}
// !FUNC 0x00404530 END

// !FUNC 0x00404d10 BEGIN
/* 404D10-404DB5 000A5 */
CEdit::CEdit() : caretBounds(0, 0, 0, 0) {}
// !FUNC 0x00404d10 END

// !FUNC 0x00404dc0 BEGIN
/* 404DC0-404DC6 00006 */
ClassRegEntry* CEdit::GetObjectClassTable() {
    return &DAT_004b33f4;
}
// !FUNC 0x00404dc0 END

// !FUNC 0x00404dd0 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x00404dd0 END

// !FUNC 0x00404df0 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x00404df0 END

// !FUNC 0x00406050 BEGIN
/* 406050-4060FC 000AC */
CEdit::~CEdit() {}
// !FUNC 0x00406050 END

// !FUNC 0x00406100 BEGIN
/* 406100-406225 00125 */
void CEdit::Render() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    IDSImage* surface = app->GetBackBuffer();
    int color = _Globals::WidgetStateFlags_ToTintColor(viewFlags & (Focused | Disabled));
    DrawFrame(surface, screenBounds, color, 0);

    CDSRect area = screenBounds;
    area.left += 5;
    area.right -= 5;
    const wchar_t* line = text.Data();
    style.color = color;
    font.value->LayOutAndRender(line ? line : PTR_DAT_004ae414, &area, surface, &style.flags);
    style.color = ~0u;
    if (showCaret) {
        CDSRect cursor(0, 0, 0, 0);
        CDSRect::Size size = caretBounds.GetSize();
        cursor.SetOrigin(area.left + caretBounds.left - 1, area.top + caretBounds.top - 1);
        cursor.BottomRight().Set(cursor.left + size.width, cursor.top + size.height);
        if (insertMode)
            cursor.top = cursor.bottom - 2;
        int limit = screenBounds.right - 3;
        if (cursor.right > limit)
            cursor.right = limit;
        surface->FillRect(&cursor, 0xcecece, 0xa0a0a0);
    }
}
// !FUNC 0x00406100 END

// !FUNC 0x00406230 BEGIN
/* 406230-406261 00031 */
CDsString CEdit::CharacterText(uchar character) {
    wchar_t result[] = {character, 0};
    return CDsString(result);
}
// !FUNC 0x00406230 END

// !FUNC 0x00406270 BEGIN
/* 406270-406285 00015 */
bool CEdit::AcceptText(CDsString) { return true; }
// !FUNC 0x00406270 END

// !FUNC 0x00406760 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x00406760 END

// !FUNC 0x00406eb0 BEGIN
/* 406EB0-407020 00170 */
bool CEdit::MoveCaret(int position) {
    int length = text.Length();
    int clipped = position > length ? length : position;
    position = clipped < 0 ? 0 : clipped;
    if (position != caretPosition) {
        CDsShortNarrowConversion characters(CStaticText::DisplayText(text));
        caretPosition = position;
        caretBounds.left = 0;
        for (position = 0; position < caretPosition; ++position)
            caretBounds.left += MeasureCharWidth(characters.text[position]) + style.charSpacing;
        uchar current = position == text.Length() ? ' ' : characters.text[position];
        caretBounds.right = caretBounds.left + MeasureCharWidth(current) + 2;
        return true;
    }
    return false;
}
// !FUNC 0x00406eb0 END

// !FUNC 0x00407020 BEGIN
/* 407020-407037 00017 */
void CEdit::RepositionCaret() {
    int position = caretPosition;
    caretPosition = -1;
    MoveCaret(position);
}
// !FUNC 0x00407020 END

// !FUNC 0x00407040 BEGIN
/* 407040-4070BD 0007D */
void CEdit::OnEvent(ushort message, uint first, uint second) {
    CDSView::OnEvent(message, first, second);
    if (message == 2 && first == reinterpret_cast<uint>(this)) {
        showCaret = true;
        insertMode = true;
        MoveCaret(text.Length());
        Scheduler_ResumeSlot(0, -1);
    } else if (message == 3 && first == reinterpret_cast<uint>(this)) {
        showCaret = false;
        Scheduler_SuspendSlot(0);
    }
}
// !FUNC 0x00407040 END

// !FUNC 0x004070c0 BEGIN
/* 4070C0-407218 00158 */
bool CEdit::SetText(CDsString value, bool refresh) {
    if (text.Compare(value)) {
        CDSRect extent(0, 0, 0, 0);
        const wchar_t* characters = CStaticText::DisplayText(value);
        CDSFont* face = static_cast<CDSFont*>(font.value);
        face->LayOutAndRender(characters, &extent, 0, &style.flags);
        if (extent.right - extent.left + 15 > bounds.right - bounds.left)
            return false;
        if (!AcceptText(value))
            return false;
        text = value;
        if (refresh)
            RepositionCaret();
        Invalidate(0, false);
        SendEventIfPresent(parent, 0x400, 0xd6, reinterpret_cast<uint>(this), 0);
    }
    return true;
}
// !FUNC 0x004070c0 END

// !FUNC 0x00407760 BEGIN
/* 407760-4078ED 0018D */
CEdit::CEdit(ViewRect area, int lengthLimit, uint charSpacing, uint flags, uint fontId)
    : caretBounds(0, 0, 0, 0) {
    flags &= 0x23;
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    CDSFont* resource = static_cast<CDSFont*>(app->resources->GetResource(fontId, 0));
    if (font.value)
        font.value->ReleaseObject();
    font.value = resource;
    style.SetSpacing(charSpacing, 0);
    style.flags = flags | 0x14;
    style.color = ~0u;
    style.colors = DAT_004ae418;
    bounds.SetOrigin(area.topLeft);
    bounds.SetCorner(area.bottomRight.x, area.bottomRight.y);
    bounds.bottom = bounds.top + 23;
    maxLength = lengthLimit;
    caretPosition = -1;
    showCaret = false;
    int height = font.value->lineHeight + 2;
    caretBounds.top = 0;
    caretBounds.bottom = height;
    MoveCaret(0);
    EnableEvents(0x215);
    options |= Focusable | 0x40;
    Scheduler_RegisterEventSlot(0, 1000, EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat);
}
// !FUNC 0x00407760 END

// !FUNC 0x004078f0 BEGIN
/* 4078F0-407B3F including the key dispatch tables */
bool CEdit::CDSView_OnKeyDown(uchar key, bool repeat) {
    if (repeat || static_cast<CDSApp*>(DAT_004b3b88)->keyState[0x11])
        return false;

    bool changed = true;
    switch (key) {
    case 0x25: // Left
        changed = MoveCaret(caretPosition - 1);
        break;
    case 0x27: // Right
        changed = MoveCaret(caretPosition + 1);
        break;
    case 0x24: // Home
        changed = MoveCaret(0);
        break;
    case 0x23: // End
        changed = MoveCaret(text.Length());
        break;
    case 0x2d: // Insert
        insertMode = !insertMode;
        break;
    case 0x2e: // Delete
        if (caretPosition < text.Length()) {
            CDsString proposed(text);
            int position = caretPosition;
            proposed.Replace(position, 1, 0, 0);
            if (!SetText(proposed, true))
                changed = false;
        } else {
            changed = false;
        }
        break;
    case 0x08: // Backspace
        if (caretPosition > 0) {
            CDsString proposed(text);
            int position = caretPosition - 1;
            proposed.Replace(position, 1, 0, 0);
            if (!SetText(proposed, false))
                changed = false;
            else
                MoveCaret(caretPosition - 1);
        } else {
            changed = false;
        }
        break;
    default:
        changed = false;
    }
    if (changed) {
        showCaret = true;
        Scheduler_SetEventLastFireMs(0, -1);
        Invalidate(0, false);
    }
    return changed;
}
// !FUNC 0x004078f0 END

// !FUNC 0x00407b40 BEGIN
/* 407B40-407D1A 001DA */
bool CEdit::CDSView_OnChar(uchar character) {
    if (character < ' ')
        return false;
    CDsString input = CharacterText(character);
    if (!input.Length())
        return false;

    bool accepted = false;
    CDsString proposed(text);
    if (!insertMode && caretPosition != proposed.Length()) {
        proposed.Replace(caretPosition, 1, input);
        if (SetText(proposed, false)) {
            MoveCaret(caretPosition + input.Length());
            accepted = true;
        }
    } else if (proposed.Length() < maxLength) {
        int position = caretPosition;
        proposed.Replace(position, 0, CStaticText::DisplayText(input), input.Length());
        if (SetText(proposed, false)) {
            MoveCaret(caretPosition + input.Length());
            accepted = true;
        }
    }
    if (accepted) {
        showCaret = true;
        Scheduler_SetEventLastFireMs(0, -1);
        Invalidate(0, false);
    }
    return accepted;
}
// !FUNC 0x00407b40 END

// !FUNC 0x00407d20 BEGIN
/* 407D20-407D49 00029 */
void CEdit::LoadViewData(const void* data) {
    SetText(*static_cast<const CDsString*>(data), true);
}
// !FUNC 0x00407d20 END

// !FUNC 0x0040ba00 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x0040ba00 END

// !FUNC 0x0040ba10 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x0040ba10 END

// !FUNC 0x004066e0 BEGIN
/* 4066E0-406747 00067 */
void* __cdecl CEdit::CreateObject() {
    return new CEdit;
}
// !FUNC 0x004066e0 END

// !FUNC 0x0047b260 BEGIN
ClassRegEntry DAT_004b33f4(0x7e1, &DAT_004b3bac, CEdit::CreateObject);
// !FUNC 0x0047b260 END

// !FUNC 0x0047df10 BEGIN
// Compiler-generated cleanup for DAT_004b33f4.
// !FUNC 0x0047df10 END

// !FUNC 0x0047b290 BEGIN
CDSInterfaceLink editUpdatedLink(&DAT_004b33f4, &DAT_004b7c40,
    CastClassInterface<CEdit, IDSUpdated>);
// !FUNC 0x0047b290 END

// !FUNC 0x0047df20 BEGIN
// Compiler-generated cleanup for editUpdatedLink.
// !FUNC 0x0047df20 END

CDSObject* CEdit::GetOwner() {
    return this;
}

void CEdit::ReleaseObject() {
    delete this;
}

// !FUNC 0x004031a0 BEGIN
/* 4031A0-4031AF 0000F */
void CNumEdit::SaveViewData(void* data) {
    *static_cast<int*>(data) = value;
}
// !FUNC 0x004031a0 END

// !FUNC 0x00404550 BEGIN
/* 404550-404587 00037 */
bool CNumEdit::CanLoseFocus(int reason) {
    if ((viewFlags & Visible) && static_cast<ushort>(reason) == 0x8002)
        return value >= minimum && value <= maximum;
    return true;
}
// !FUNC 0x00404550 END

// !FUNC 0x00406290 BEGIN
/* 406290-4062F7 00067 */
bool CNumEdit::AcceptText(CDsString proposed) {
    value = proposed.ToInt();
    return true;
}
// !FUNC 0x00406290 END

// !FUNC 0x00406750 BEGIN
/* 406750-406756 00006 */
ClassRegEntry* CNumEdit::GetObjectClassTable() {
    return &DAT_004b3414;
}
// !FUNC 0x00406750 END

// !FUNC 0x00407220 BEGIN
/* 407220-4072AD 0008D */
void CNumEdit::CNumEdit_SetValue(int number) {
    CDsString formatted;
    formatted.Assign(static_cast<long>(number));
    SetText(formatted, true);
}
// !FUNC 0x00407220 END

// !FUNC 0x004073e0 BEGIN
/* 4073E0-40745B 0007B */
void* __cdecl CNumEdit::CreateObject() {
    return new CNumEdit;
}
// !FUNC 0x004073e0 END

// !FUNC 0x00407d50 BEGIN
/* 407D50-407DD7 00087 */
CNumEdit::CNumEdit(ViewRect rect, int lengthLimit, int lower, int upper, uint charSpacing)
    : CEdit(rect, lengthLimit, charSpacing, 0, 0x100af) {
    options |= 0x40;
    value = minimum = lower;
    maximum = upper;
}
// !FUNC 0x00407d50 END

// !FUNC 0x00407de0 BEGIN
/* 407DE0-407DFC 0001C */
bool CNumEdit::CDSView_OnChar(uchar character) {
    if (character >= '0' && character <= '9')
        return CEdit::CDSView_OnChar(character);
    return false;
}
// !FUNC 0x00407de0 END

// !FUNC 0x00407e00 BEGIN
/* 407E00-407E0F 0000F */
void CNumEdit::LoadViewData(const void* data) {
    CNumEdit_SetValue(*static_cast<const int*>(data));
}
// !FUNC 0x00407e00 END

// !FUNC 0x0047b2c0 BEGIN
ClassRegEntry DAT_004b3414(0x7f6, &DAT_004b33f4, CNumEdit::CreateObject);
// !FUNC 0x0047b2c0 END

// !FUNC 0x0047df30 BEGIN
// Compiler-generated cleanup for DAT_004b3414.
// !FUNC 0x0047df30 END
