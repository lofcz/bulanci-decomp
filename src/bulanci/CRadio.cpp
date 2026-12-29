#include "_Globals.h"
#include "CRadio.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"

static const uint radioImageKeys[5] = { 0x10079, 0x10077, 0x1007a, 0x10078, 0x1007b };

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
char** CRadio::GetObjectClassTable() {
    return reinterpret_cast<char**>(&radioClass);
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
    CDSFont* loaded = reinterpret_cast<CDSFont*>(catalog->GetResource(*reinterpret_cast<const uint*>(&DAT_004ae404), 0));
    if (font.value)
        font.value->ReleaseObject();
    font.value = loaded;
    for (int i = 0; i < 5; ++i) {
        CDSRegisteredObject* object = catalog->GetResource(radioImageKeys[i], 0);
        if (images[i].image)
            images[i]->Release();
        if (object)
            images[i].image = static_cast<IDSImage*>(object->CheckedCast(DAT_004b826c));
    }
    hovered = pressed = selected = 0xff;
    style.colors = reinterpret_cast<uint*>(&DAT_004ae418);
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
