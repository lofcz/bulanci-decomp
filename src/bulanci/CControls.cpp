// !PROLOGUE BEGIN
#include "_Globals.h"
#include "CControls.h"
#include "GameEvent.h"
#include "CDSFont.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include <string.h>
// !PROLOGUE END

namespace {
    enum ControlImage {
        ButtonHover = 0x1001e, ButtonNormal, ButtonPressed,
        RadioUncheckedHover = 0x10077, RadioCheckedHover, RadioUnchecked, RadioChecked, RadioPressed
    };
    const uint NoFill = ~0u;
}

static uint radioImageKeys[5] = {
    RadioUnchecked, RadioUncheckedHover, RadioChecked, RadioCheckedHover, RadioPressed
};
uint defaultFontId = CStaticText::DefaultFont;
static uint buttonImageKeys[3] = { ButtonNormal, ButtonHover, ButtonPressed };
const wchar_t* emptyControlText = L"";
uint defaultTextColors[CStaticText::StyleColorCount] = { 0, ControlColor::Text, 0xadadad, 0x949494 };

// !FUNC 0x0047b080 BEGIN
ClassRegEntry radioClass(CRadio::ClassId, &viewClass, CRadio::CreateObject);
// !FUNC 0x0047b080 END

// !FUNC 0x0047de70 BEGIN
// !FUNC 0x0047de70 END

// !FUNC 0x00402f40 BEGIN
int _Globals::WidgetStateFlags_ToTintColor(ushort flags) {
    if (flags & CDSView::Disabled)
        return ControlColor::DisabledTint;
    return (flags & CDSView::Focused) ? ControlColor::FocusTint : ControlColor::NormalTint;
}
// !FUNC 0x00402f40 END

// !FUNC 0x00407ec0 BEGIN
void* CRadio::CreateObject() {
    return new CRadio;
}
// !FUNC 0x00407ec0 END

// !FUNC 0x00403d20 BEGIN
void CRadio::SetItemEnabled(int index, bool enabled) {
    Option* item = OptionAt(index);
    if (enabled)
        item->flags &= ~Option::Disabled;
    else
        item->flags |= Option::Disabled;
    Invalidate(0, false);
}
// !FUNC 0x00403d20 END

// !FUNC 0x00402fb0 BEGIN
void CRadio::OnMouseDown(const int*, ushort buttons) {
    if (AcquireKeyboardFocus() && buttons == MK_LBUTTON && hovered != NoOption) {
        pressed = hovered;
        ClaimModalFocusOnPress();
        Invalidate(0, false);
        tracking = true;
        CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
            CDSAudioPlayer::EffectsChannel, 0, CDSAudioBank::RadioPressSample, 0, 0, true), false);
    }
}
// !FUNC 0x00402fb0 END

// !FUNC 0x00403010 BEGIN
uint CRadio::GetViewDataSize() {
    return sizeof(selected);
}
// !FUNC 0x00403010 END

// !FUNC 0x00403020 BEGIN
void CRadio::OnMouseLeave(const int*) {
    hovered = NoOption;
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
    area.left = bounds.left + CRadio::LabelGap + side;
    area.right = area.left + width - side - CRadio::LabelGap;
    area.bottom = bounds.top + side;
}

// !FUNC 0x00403ac0 BEGIN
void CRadio::Render() {
    int side = images[Unchecked]->dimensions.y;
    RECT icon, label;
    SetRadioIconRect(icon, screenBounds, side);
    SetRadioLabelRect(label, screenBounds.right - screenBounds.left, side, screenBounds);
    uint tint = _Globals::WidgetStateFlags_ToTintColor(viewFlags & (Focused | Disabled));
    if (tint != ControlColor::FocusTint) {
        for (int i = 0; i < ImageCount; ++i)
            images[i]->opacity = static_cast<uchar>(tint);
        style.color = tint;
    }
    CDSApp* app = dsApp;
    IDSImage* raster = app->GetBackBuffer();
    uchar rows = static_cast<uchar>(choices.size);
    for (uchar row = 0; row < rows; ++row) {
        Option* item = OptionAt(row);
        int state = PressedImage;
        if (row != pressed) {
            state = Unchecked;
            if (row == selected)
                state = Checked;
            if (row == hovered)
                ++state;
        }
        if (item->flags & Option::Disabled) {
            images[state]->opacity = ControlColor::DisabledOpacity;
            style.color = ControlColor::DisabledTint;
        }
        raster->BlitDispatch(&icon, images[state], 0, 0);
        font->LayOutAndRender(
            CStaticText::DisplayText(item->label), &label, raster, style);
        if (item->flags & Option::Disabled) {
            images[state]->opacity = static_cast<uchar>(tint);
            style.color = tint;
        }
        icon.top += side + RowGap;
        icon.bottom += side + RowGap;
        label.top += side + RowGap;
        label.bottom += side + RowGap;
    }
    if (tint != ControlColor::FocusTint) {
        for (int i = 0; i < ImageCount; ++i)
            images[i]->opacity = ControlColor::Opaque;
        style.color = CDSFont::TextStyle::UseGlyphColors;
    }
}
// !FUNC 0x00403ac0 END

// !FUNC 0x00403cc0 BEGIN
void CRadio::SetSelected(uchar index) {
    if (index != selected) {
        selected = index;
        SendEventIfPresent(parent, CDSEventRecord::Broadcast, GameEvent::RadioChanged,
                           reinterpret_cast<uint>(this), 0);
        Invalidate(0, false);
    }
}
// !FUNC 0x00403cc0 END

// !FUNC 0x00403d10 BEGIN
void CRadio::LoadViewData(const void* data) {
    SetSelected(*static_cast<const uchar*>(data));
}
// !FUNC 0x00403d10 END

// !FUNC 0x00405240 BEGIN
void CRadio::OnMouseUp(const int*, ushort buttons) {
    if ((buttons & MK_LBUTTON) && pressed != NoOption) {
        CDSView_OnMouseUpModalInputRefresh();
        tracking = false;
        if (hovered == pressed)
            SetSelected(pressed);
        Invalidate(0, false);
        pressed = NoOption;
    }
}
// !FUNC 0x00405240 END

// !FUNC 0x00407300 BEGIN
CRadio::CRadio() {}
// !FUNC 0x00407300 END

// !FUNC 0x004073a0 BEGIN
ClassRegEntry* CRadio::GetObjectClassTable() {
    return &radioClass;
}
// !FUNC 0x004073a0 END

// !FUNC 0x004073b0 BEGIN
// !FUNC 0x004073b0 END

// !FUNC 0x004073c0 BEGIN
// !FUNC 0x004073c0 END

// !FUNC 0x004073d0 BEGIN
// !FUNC 0x004073d0 END

// !FUNC 0x00407500 BEGIN
CRadio::~CRadio() {
    int remaining = choices.size;
    while (remaining)
        delete OptionAt(--remaining);
    choices.Clear();
}
// !FUNC 0x00407500 END

// !FUNC 0x00407f30 BEGIN
// !FUNC 0x00407f30 END

// !FUNC 0x00408540 BEGIN
CRadio::CRadio(CDSImage::Point location) {
    IDSStorage* catalog = dsApp->resources;
    CDSRect::Corner& end = bounds.BottomRight();
    end.Set(location.x, location.y);
    bounds.TopLeft().Set(end);
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.flags = CDSFont::TextStyle::Middle;
    style.charSpacing = 2;
    style.lineSpacing = 0;
    font.Reset(static_cast<CDSFont*>(catalog->GetResource(defaultFontId, 0)));
    for (int i = 0; i < ImageCount; ++i)
        images[i].AssignResource(catalog->GetResource(radioImageKeys[i], 0));
    hovered = pressed = selected = NoOption;
    style.colors = defaultTextColors;
    tracking = false;
    EnableEvents(CDSEventRecord::MouseEvents);
    EnableOptions(Focusable);
}
// !FUNC 0x00408540 END

// !FUNC 0x0040aa00 BEGIN
void CRadio::SaveViewData(void* data) {
    *static_cast<uchar*>(data) = selected;
}
// !FUNC 0x0040aa00 END

// !FUNC 0x004075f0 BEGIN
void CRadio::AddOption(CDsString label, uint flags) {
    style.flags |= CDSFont::TextStyle::Fit;
    CDSRect text(0, 0, 0, 0);
    const wchar_t* str = CStaticText::DisplayText(label);
    CDSFont* face = font;
    face->LayOutAndRender(str, &text, 0, style);
    style.flags &= ~CDSFont::TextStyle::Fit;
    int height = Height() + images[Unchecked]->dimensions.y;
    if (choices.size)
        height += RowGap;
    int current = Width();
    int width = images[Unchecked]->dimensions.x + text.right - text.left + LabelGap;
    if (current > width)
        width = current;
    SetSize(width, height);
    Option* item = new Option;
    item->label = label;
    item->flags = flags;
    choices.Insert(item, 0, true);
}
// !FUNC 0x004075f0 END

// !FUNC 0x00405280 BEGIN
uchar CRadio::HitTestRowAtPoint(const int* point) {
    if (!Contains(screenBounds, point[0], point[1]))
        return NoOption;
    int row = (point[1] - screenBounds.top) / (images[Unchecked]->dimensions.y + RowGap);
    if (row < 0 || row >= choices.size)
        return NoOption;
    Option* item = OptionAt(row);
    return (item->flags & Option::Disabled) ? NoOption : row;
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
ClassRegEntry staticTextClass(CStaticText::ClassId, &viewClass, CStaticText::CreateObject);
// !FUNC 0x0047b0b0 END

// !FUNC 0x0047de80 BEGIN
// !FUNC 0x0047de80 END

// !FUNC 0x00403040 BEGIN
void CStaticText::CStaticText_SetStyle(uint* colors, int count) {
    memcpy(styleColors, colors, count * sizeof(*colors));
}
// !FUNC 0x00403040 END

// !FUNC 0x00404910 BEGIN
CStaticText::CStaticText() {
    for (int i = 0; i < StyleColorCount; ++i)
        styleColors[i] = TextStyle::UseGlyphColors;
}
// !FUNC 0x00404910 END

// !FUNC 0x00404970 BEGIN
ClassRegEntry* CStaticText::GetObjectClassTable() {
    return &staticTextClass;
}
// !FUNC 0x00404970 END

// !FUNC 0x00404980 BEGIN
// !FUNC 0x00404980 END

// !FUNC 0x00404990 BEGIN
// !FUNC 0x00404990 END

// !FUNC 0x004049a0 BEGIN
// !FUNC 0x004049a0 END

// !FUNC 0x004052e0 BEGIN
CStaticText::~CStaticText() {}
// !FUNC 0x004052e0 END

// !FUNC 0x00405370 BEGIN
void CStaticText::SetLabel(CDsString text) {
    label = text;
    if (style.flags & TextStyle::Fit) {
        CDSRect area = bounds;
        font->LayOutAndRender(DisplayText(label), &area, 0, style);
        AdaptDisplayRect(&area);
    }
    Invalidate(0, false);
}
// !FUNC 0x00405370 END

// !FUNC 0x00405440 BEGIN
void CStaticText::SetLayout(int charSpacing, int lineSpacing) {
    style.charSpacing = charSpacing;
    style.lineSpacing = lineSpacing;
    TextStyle& layout = style;
    if (layout.flags & TextStyle::Fit) {
        CDSRect area = bounds;
        font->LayOutAndRender(DisplayText(label), &area, 0, layout);
        AdaptDisplayRect(&area);
    } else {
        Invalidate(0, false);
    }
}
// !FUNC 0x00405440 END

// !FUNC 0x004054d0 BEGIN
void CStaticText::Render() {
    if (!customColor) {
        style.color = ControlColor::FocusTint;
        if (viewFlags & Disabled)
            style.color = ControlColor::DisabledTint;
    }
    RECT area = screenBounds;
    IDSImage* surface = dsApp->GetBackBuffer();
    font->LayOutAndRender(DisplayText(label), &area, surface, style);
    style.color = CDSFont::TextStyle::UseGlyphColors;
}
// !FUNC 0x004054d0 END

// !FUNC 0x00406450 BEGIN
void* __cdecl CStaticText::CreateObject() {
    return new CStaticText;
}
// !FUNC 0x00406450 END

// !FUNC 0x004064c0 BEGIN
// !FUNC 0x004064c0 END

// !FUNC 0x00406a50 BEGIN
CStaticText::CStaticText(CDSImage::Point origin, CDsString text, uint charSpacing, uint fontId) {
    for (int i = 0; i < StyleColorCount; ++i)
        styleColors[i] = TextStyle::UseGlyphColors;
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.colors = styleColors;
    TextStyle& layout = style;
    layout.flags = TextStyle::Fit;
    style.charSpacing = charSpacing;
    style.lineSpacing = 0;
    label = text;
    font.Reset(static_cast<CDSFont*>(dsApp->resources->GetResource(fontId, 0)));
    bounds.SetOrigin(origin);
    font->LayOutAndRender(DisplayText(label), &bounds, 0, layout);
    customColor = false;
    CStaticText_SetStyle(defaultTextColors, StyleColorCount);
}
// !FUNC 0x00406a50 END

// !FUNC 0x00406ba0 BEGIN
CStaticText::CStaticText(ViewRect area, CDsString text, int charSpacing, int options, uint fontId) {
    uint* colors = styleColors;
    for (int i = 0; i < StyleColorCount; ++i)
        colors[i] = TextStyle::UseGlyphColors;
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.flags = options & ~TextStyle::Fit;
    style.colors = colors;
    style.SetSpacing(charSpacing, 0);
    label = text;
    font.Reset(static_cast<CDSFont*>(dsApp->resources->GetResource(fontId, 0)));
    area.CopyTo(bounds);
    customColor = false;
    CStaticText_SetStyle(defaultTextColors, StyleColorCount);
}
// !FUNC 0x00406ba0 END

static inline uchar WindowKeyState(int key) {
    return dsApp->keyState[key];
}

// !FUNC 0x00403d60 BEGIN
bool CWindow::CDSView_OnKeyDown(uchar key, bool systemKey) {
    switch (key) {
    case VK_TAB:
        if (!systemKey && FocusSibling(!(WindowKeyState(VK_SHIFT) & CDSApp::KeyDown)))
            return true;
        break;
    case VK_ESCAPE:
        if (!systemKey) {
            PostEventIfPresent(this, CDSEventRecord::Command, CDSEventRecord::Cancel, 0, 0);
            return true;
        }
        break;
    }
    bool handled = CDSView::CDSView_OnKeyDown(key, systemKey);
    if (!handled && key == VK_RETURN && !systemKey && !(WindowKeyState(VK_CONTROL) & CDSApp::AnyKeyDown)) {
        PostEventIfPresent(this, CDSEventRecord::Broadcast, CDSEventRecord::DefaultAction, 0, 0);
        return true;
    }
    return handled;
}
// !FUNC 0x00403d60 END

// !FUNC 0x004049b0 BEGIN
ClassRegEntry* CWindow::GetObjectClassTable() {
    return &windowClass;
}
// !FUNC 0x004049b0 END

static inline void Inset(CDSRect& area, int border) {
    area.Offset(border, border);
    area.BottomRight().Offset(-2 * border, -2 * border);
}

// !FUNC 0x00404e80 BEGIN
void DrawFrame(IDSImage* buffer, const RECT& bounds, int alpha, uint fill) {
    CDSRect area = bounds;
    buffer->DrawRectOutline(&area, ControlColor::FrameEdge, alpha);
    Inset(area, 1);
    buffer->DrawRectOutline(&area, ControlColor::FrameGroove, alpha);
    Inset(area, 1);
    buffer->DrawRectOutline(&area, ControlColor::FrameEdge, alpha);
    if (fill != NoFill) {
        Inset(area, 1);
        buffer->FillRect(&area, fill, alpha);
    }
}
// !FUNC 0x00404e80 END

// !FUNC 0x00405560 BEGIN
CWindow::CWindow(ViewRect rect, bool paintBackground) {
    rect.CopyTo(bounds);
    fillBackground = paintBackground;
    EnableEvents(CDSEventRecord::AllEvents);
    EnableOptions(Focusable);
}
// !FUNC 0x00405560 END

// !FUNC 0x004055c0 BEGIN
void CWindow::Render() {
    CDSImage::Raster* buffer = dsApp->GetBackBuffer();
    if (fillBackground)
        DrawFrame(buffer, screenBounds, ControlColor::WindowOpacity, 0);
    CDSView::Render();
}
// !FUNC 0x004055c0 END

// !FUNC 0x004064e0 BEGIN
void* __cdecl CWindow::Create() {
    return new CWindow;
}
// !FUNC 0x004064e0 END

// !FUNC 0x0040bc10 BEGIN
// !FUNC 0x0040bc10 END

// !FUNC 0x0040be20 BEGIN
// !FUNC 0x0040be20 END

// !FUNC 0x0040c540 BEGIN
// !FUNC 0x0040c540 END

// !FUNC 0x0040f120 BEGIN
// !FUNC 0x0040f120 END

// !FUNC 0x0042ccd0 BEGIN
bool CWindow::FocusSibling(bool forward) {
    CDSView* target = FindNextFocusable(forward);
    if (target)
        return target->AcquireKeyboardFocus();
    return true;
}
// !FUNC 0x0042ccd0 END

// !FUNC 0x00401910 BEGIN
// !FUNC 0x00401910 END

// !FUNC 0x0047b0e0 BEGIN
ClassRegEntry windowClass(CWindow::ClassId, &viewClass, CWindow::Create);
// !FUNC 0x0047b0e0 END

// !FUNC 0x0047de90 BEGIN
// !FUNC 0x0047de90 END

// !FUNC 0x0047b110 BEGIN
ClassRegEntry buttonClass(CButton::ClassId, &viewClass, CButton::CreateObject);
// !FUNC 0x0047b110 END

// !FUNC 0x0047dea0 BEGIN
// !FUNC 0x0047dea0 END

void CButton::OnMouseEnter(const int*) {
    Invalidate(0, false);
}

void CButton::OnMouseLeave(const int*) {
    Invalidate(0, false);
}

// !FUNC 0x004030b0 BEGIN
void CButton::PlayClickSound() {
    if (clickSound != Silent) {
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, 0, clickSound, 0, 0, true), false);
    }
}
// !FUNC 0x004030b0 END

// !FUNC 0x004030e0 BEGIN
void CButton::OnMouseDown(const int*, ushort buttons) {
    if (buttons == MK_LBUTTON && AcquireKeyboardFocus()) {
        pressed = true;
        PlayClickSound();
        ClaimModalFocusOnPress();
        Invalidate(0, false);
    }
}
// !FUNC 0x004030e0 END

// !FUNC 0x00403f20 BEGIN
void CButton::OnMouseUp(const int* point, ushort buttons) {
    if ((buttons & MK_LBUTTON) && pressed) {
        pressed = false;
        CDSView_OnMouseUpModalInputRefresh();
        Invalidate(0, false);
        if (HitTest(point))
            PostEventIfPresent(parent, CDSEventRecord::Command, command, 0, 0);
    }
}
// !FUNC 0x00403f20 END

// !FUNC 0x00403f90 BEGIN
bool CButton::CDSView_OnKeyDown(uchar key, bool systemKey) {
    if (pressed || systemKey || (dsApp->keyState[VK_CONTROL] & CDSApp::AnyKeyDown))
        return false;
    switch (key) {
    case VK_RETURN:
        PostEventIfPresent(parent, CDSEventRecord::Command, command, 0, 0);
        PlayClickSound();
        return true;
    case VK_LEFT:
    case VK_UP:
        static_cast<CWindow*>(parent)->FocusSibling(false);
        return true;
    case VK_RIGHT:
    case VK_DOWN:
        static_cast<CWindow*>(parent)->FocusSibling(true);
        return true;
    }
    return false;
}
// !FUNC 0x00403f90 END

// !FUNC 0x00404060 BEGIN
void CButton::OnEvent(ushort message, uint, uint) {
    if (!pressed && message == CDSEventRecord::DefaultAction && defaultButton &&
        (viewFlags & (Visible | Disabled)) == Visible) {
        PostEventIfPresent(parent, CDSEventRecord::Command, command, 0, 0);
        PlayClickSound();
    }
}
// !FUNC 0x00404060 END

// !FUNC 0x00404b10 BEGIN
CButton::CButton() {}
// !FUNC 0x00404b10 END

// !FUNC 0x00404ba0 BEGIN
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
    if (color != ControlColor::FocusTint) {
        images[NormalImage]->opacity = uchar(color);
        images[HoverImage]->opacity = uchar(color);
        images[PressedImage]->opacity = uchar(color);
        style.color = color;
    }

    ImageState state = NormalImage;
    if (pressed)
        state = PressedImage;
    else if (viewFlags & MouseOver)
        state = HoverImage;

    IDSImage* surface = dsApp->GetBackBuffer();
    surface->BlitDispatch(&screenBounds, images[state], 0, 0);
    RECT area = screenBounds;
    if (pressed) {
        ++area.top;
        ++area.bottom;
    }
    font->LayOutAndRender(CStaticText::DisplayText(label), &area, surface, style);

    if (color != ControlColor::FocusTint) {
        images[NormalImage]->opacity = ControlColor::Opaque;
        images[HoverImage]->opacity = ControlColor::Opaque;
        images[PressedImage]->opacity = ControlColor::Opaque;
        style.color = CDSFont::TextStyle::UseGlyphColors;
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
                 bool isDefault, int sound, void* imageResources) {
    IDSStorage* catalog = dsApp->resources;
    const uint* ids = static_cast<const uint*>(imageResources);
    if (!ids)
        ids = buttonImageKeys;
    for (int i = 0; i < ImageCount; ++i)
        images[i].AssignResource(catalog->GetResource(ids[i], 0));
    font.Reset(static_cast<CDSFont*>(catalog->GetResource(CStaticText::ButtonFont, 0)));
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.flags = CDSFont::TextStyle::Center | CDSFont::TextStyle::Middle;
    style.SetSpacing(1, 0);
    style.colors = defaultTextColors;
    bounds.SetOrigin(location);
    const CDSImage::Point& size = images[NormalImage]->dimensions;
    bounds.SetSize(CDSImage::Point(size.x, size.y));
    label = caption;
    command = commandId;
    defaultButton = isDefault;
    pressed = false;
    clickSound = sound;
    EnableEvents(CDSEventRecord::KeyDown | CDSEventRecord::MouseMove | CDSEventRecord::MouseDown |
                 CDSEventRecord::MouseUp | CDSEventRecord::Notify);
    EnableOptions(Focusable);
}
// !FUNC 0x004087f0 END

// !FUNC 0x00403120 BEGIN
void CScroller::OnTimer(uint) {
    Invalidate(0, false);
    pendingScrolls = 0;
    Scheduler_SuspendSlot(ScrollTimer);
}
// !FUNC 0x00403120 END

// !FUNC 0x004033d0 BEGIN
CScroller::CScroller()
    : horizontal(0), vertical(0) {}
// !FUNC 0x004033d0 END

// !FUNC 0x00403470 BEGIN
ClassRegEntry* CScroller::GetObjectClassTable() {
    return &scrollerClass;
}
// !FUNC 0x00403470 END

// !FUNC 0x00403480 BEGIN
// !FUNC 0x00403480 END

// !FUNC 0x00403490 BEGIN
// !FUNC 0x00403490 END

// !FUNC 0x004034b0 BEGIN
// !FUNC 0x004034b0 END

// !FUNC 0x004034c0 BEGIN
// !FUNC 0x004034c0 END

// !FUNC 0x004034e0 BEGIN
// !FUNC 0x004034e0 END

// !FUNC 0x004040c0 BEGIN
void CScroller::ResetScrollSchedulerSlot() {
    if (Scheduler_GetEventSlot(ScrollTimer)->IsSuspended())
        Scheduler_ResumeSlot(ScrollTimer, EventSlot::Now);
    Scheduler_SetEventLastFireMs(ScrollTimer, EventSlot::Now);
    ++pendingScrolls;
}
// !FUNC 0x004040c0 END

// !FUNC 0x00404110 BEGIN
void CScroller::OnEvent(ushort eventId, uint sender, uint data) {
    CDSView::OnEvent(eventId, sender, data);
    if (eventId == CDSEventRecord::ScrollChanged) {
        if (sender == reinterpret_cast<uint>(horizontal)) {
            scroll.x = horizontal->Value();
            ResetScrollSchedulerSlot();
        } else if (sender == reinterpret_cast<uint>(vertical)) {
            scroll.y = vertical->Value();
            ResetScrollSchedulerSlot();
        }
    }
}
// !FUNC 0x00404110 END

// !FUNC 0x00404be0 BEGIN
void* __cdecl CScroller::CreateObject() {
    return new CScroller;
}
// !FUNC 0x00404be0 END

// !FUNC 0x00404de0 BEGIN
// !FUNC 0x00404de0 END

// !FUNC 0x004057c0 BEGIN
void CScroller::Render() {
    CDSView::Render();
    IDSImage* surface = dsApp->GetBackBuffer();
    int tint = _Globals::WidgetStateFlags_ToTintColor(viewFlags & (Focused | Disabled));
    DrawFrame(surface, screenBounds, tint, NoFill);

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
bool CScroller::CDSView_OnKeyDown(uchar key, bool systemKey) {
    if (horizontal->HandlePageKeys(key, systemKey))
        return true;
    if (vertical->HandlePageKeys(key, systemKey))
        return true;
    return false;
}
// !FUNC 0x00405930 END

// !FUNC 0x00405af0 BEGIN
void CScroller::CDSView_SetRect(CDSRect* rect) {
    CDSView::CDSView_SetRect(rect);
    UpdateScrollbars(bounds);
}
// !FUNC 0x00405af0 END

// !FUNC 0x00406cc0 BEGIN
bool CScroller::CDSView_OnKeyUp(uchar key, bool systemKey) {
    if (horizontal->ReleasePageKeys(key, systemKey))
        return true;
    if (vertical->ReleasePageKeys(key, systemKey))
        return true;
    return false;
}
// !FUNC 0x00406cc0 END

// !FUNC 0x004089c0 BEGIN
CScroller::CScroller(ViewRect area) {
    bounds.SetOrigin(area.topLeft);
    bounds.SetCorner(area.bottomRight.x, area.bottomRight.y);
    area.bottomRight.x = area.topLeft.x + InitialBarSize;
    vertical = new CScrollBar(area, 0);
    const CDSRect& frame = GetBounds();
    area.topLeft = CDSImage::Point(frame.left, frame.top);
    area.bottomRight = CDSImage::Point(frame.right, frame.bottom);
    area.bottomRight.y = area.topLeft.y + InitialBarSize;
    horizontal = new CScrollBar(area, 0);

    int barHeight = CScrollBar::Height(horizontal->GetBounds());
    int barWidth = CScrollBar::Width(vertical->GetBounds());
    vertical->SetPosition(CScrollBar::Width(GetBounds()) - barWidth - FrameWidth, FrameWidth);
    vertical->GrowBy(0, -FrameInset - barHeight);
    vertical->anchors = AdjustLeft | AdjustRight | AdjustBottom;
    horizontal->SetPosition(FrameWidth, CScrollBar::Height(GetBounds()) - barHeight - FrameWidth);
    horizontal->GrowBy(-FrameInset - barWidth, 0);
    horizontal->anchors = AdjustTop | AdjustRight | AdjustBottom;
    CDSView_AddChild(vertical, 0);
    CDSView_AddChild(horizontal, 0);

    scroll = CDSImage::Point(0, 0);
    EnableEvents(CDSEventRecord::KeyDown | CDSEventRecord::KeyUp | CDSEventRecord::MouseMove |
                 CDSEventRecord::MouseDown | CDSEventRecord::MouseUp | CDSEventRecord::Notify);
    EnableOptions(Focusable);
    Scheduler_RegisterEventSlot(ScrollTimer, ScrollDelayMs, EventSlot::Suspended | EventSlot::Repeat);
    pendingScrolls = 0;
}
// !FUNC 0x004089c0 END

// !FUNC 0x004229a0 BEGIN
// !FUNC 0x004229a0 END

// !FUNC 0x00402e20 BEGIN
// !FUNC 0x00402e20 END

// !FUNC 0x00405970 BEGIN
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
    horizontal->CScrollBar_SetScrollRange(0, needHorizontal ? extent.x - availableWidth : 0);
    horizontal->SetSize(needVertical ? viewWidth - thickness - FrameInset : viewWidth - FrameInset, thickness);
    vertical->CScrollBar_SetScrollRange(0, needVertical ? extent.y - availableHeight : 0);
    vertical->SetSize(thickness, needHorizontal ? viewHeight - thickness - FrameInset : viewHeight - FrameInset);
    CDSImage::Point offset;
    offset.y = vertical->Value();
    offset.x = horizontal->Value();
    scroll = offset;
}
// !FUNC 0x00405970 END

// !FUNC 0x0047b140 BEGIN
ClassRegEntry scrollerClass(CScroller::ClassId, &viewClass, CScroller::CreateObject);
// !FUNC 0x0047b140 END

// !FUNC 0x0047deb0 BEGIN
// !FUNC 0x0047deb0 END

// !FUNC 0x0047b170 BEGIN
CDSInterfaceLink scrollerUpdatedLink(&scrollerClass, &updatedInterface,
    CastClassInterface<CScroller, IDSUpdated>);
// !FUNC 0x0047b170 END

// !FUNC 0x0047dec0 BEGIN
// !FUNC 0x0047dec0 END

CDSObject* CScroller::GetOwner() {
    return this;
}

void CScroller::ReleaseObject() {
    delete this;
}

// !FUNC 0x00404100 BEGIN
int CScroller::GetScrollbarThickness() {
    const RECT& track = horizontal->GetBounds();
    return track.bottom - track.top;
}
// !FUNC 0x00404100 END

// !FUNC 0x00404180 BEGIN
void CScroller::GetContentRect(CDSRect* rect) {
    rect->SetOrigin(screenBounds.left + FrameWidth, screenBounds.top + FrameWidth);
    rect->BottomRight().Set(screenBounds.right - FrameWidth, screenBounds.bottom - FrameWidth);
    int thickness = GetScrollbarThickness();
    if (horizontal->IsVisible())
        rect->bottom -= thickness;
    if (vertical->IsVisible())
        rect->right -= thickness;
}
// !FUNC 0x00404180 END

// !FUNC 0x004041e0 BEGIN
void CListViewer::CListViewer_GetContentAreaSize(ContentSize* size) {
    int clientHeight = Height();
    size->width = Width();
    size->height = clientHeight;
    size->width -= FrameInset;
    size->height -= FrameInset;
    int thickness = GetScrollbarThickness();
    if (horizontal->IsVisible())
        size->height -= thickness;
    if (vertical->IsVisible())
        size->width -= thickness;
}
// !FUNC 0x004041e0 END

// !FUNC 0x00404240 BEGIN
void CListViewer::GetVisibleRect(CDSRect* rect) {
    ContentSize client;
    CListViewer_GetContentAreaSize(&client);
    rect->SetOrigin(scroll);
    rect->BottomRight().Set(rect->left + client.width, rect->top + client.height);
}
// !FUNC 0x00404240 END

// !FUNC 0x00404290 BEGIN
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
void CListViewer::InvalidateItem(Item* item) {
    CDSRect rect(0, 0, 0, 0);
    CListViewer_IndexToItemRect(item->index, &rect);
    rect.Offset(FrameWidth - scroll.x, FrameWidth - scroll.y);
    Invalidate(&rect, false);
}
// !FUNC 0x00404320 END

// !FUNC 0x00404390 BEGIN
void CListViewer::UpdateContentSize(const RECT& area) {
    if (!items.size) {
        extent.Set(0, 0);
        return;
    }

    const int padding = 2;
    int availableWidth = area.right - area.left;
    int availableHeight = area.bottom - area.top;
    int thickness = GetScrollbarThickness();
    bool itemClipped = false;
    int itemsWithBar, itemsPerLine;
    if (layoutFlags & ByColumn) {
        itemsWithBar = (availableHeight - thickness - padding) / itemSize.y;
        itemsPerLine = (availableHeight - padding) / itemSize.y;
    } else {
        itemsWithBar = (availableWidth - thickness - padding) / itemSize.x;
        itemsPerLine = (availableWidth - padding) / itemSize.x;
    }
    if (!itemsWithBar)
        itemsWithBar = 1;
    if (!itemsPerLine) {
        itemsPerLine = 1;
        itemClipped = true;
    }
    if (itemsWithBar != itemsPerLine) {
        int lines = (items.size + itemsPerLine - 1) / itemsPerLine;
        if (layoutFlags & ByColumn) {
            int room = availableWidth - padding;
            if (itemClipped)
                room -= thickness;
            if (itemSize.x * lines > room)
                itemsPerLine = itemsWithBar;
        } else {
            int room = availableHeight - padding;
            if (itemClipped)
                room -= thickness;
            if (itemSize.y * lines > room)
                itemsPerLine = itemsWithBar;
        }
    }
    if (layoutFlags & ByColumn) {
        extent.y = itemsPerLine;
        extent.x = (items.size + itemsPerLine - 1) / itemsPerLine;
    } else {
        extent.x = itemsPerLine;
        extent.y = (items.size + itemsPerLine - 1) / itemsPerLine;
    }
    extent.x *= itemSize.x;
    extent.y *= itemSize.y;
}
// !FUNC 0x00404390 END

// !FUNC 0x004044f0 BEGIN
void CListViewer::MapPointToContent(CDSImage::Point* result, const int* point) {
    result->Set(point);
    int dx = scroll.x - screenBounds.left - FrameWidth;
    int dy = scroll.y - screenBounds.top - FrameWidth;
    result->x += dx;
    result->y += dy;
}
// !FUNC 0x004044f0 END

// !FUNC 0x004058f0 BEGIN
void CListViewer::SetScrollbarValues(int x, int y) {
    if (horizontal->IsVisible())
        horizontal->CScrollBar_SetValue(x);
    if (vertical->IsVisible())
        vertical->CScrollBar_SetValue(y);
}
// !FUNC 0x004058f0 END

// !FUNC 0x00405b10 BEGIN
void CListViewer::SetItemSize(int width, int height) {
    itemSize.Set(width, height);
    UpdateContentSize(bounds);
}
// !FUNC 0x00405b10 END

// !FUNC 0x00405b30 BEGIN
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
    return index >= 0 && index < items.size ? ItemAt(index) : 0;
}
// !FUNC 0x00405b30 END

// !FUNC 0x00405bc0 BEGIN
void CListViewer::ReindexItemsFrom(int index) {
    int count = items.size;
    for (; index < count; ++index)
        ItemAt(index)->index = index;
}
// !FUNC 0x00405bc0 END

// !FUNC 0x00405bf0 BEGIN
void CListViewer::ClearSelectedItems() {
    if (layoutFlags & NoSelection)
        return;
    int remaining = selected.size;
    while (remaining) {
        Item* item = SelectedItemAt(--remaining);
        item->flags &= ~Item::Selected;
        InvalidateItem(item);
    }
    selected.Clear();
}
// !FUNC 0x00405bf0 END

// !FUNC 0x00405c40 BEGIN
void CListViewer::ClearContent() {
    ClearSelectedItems();
    int remaining = items.size;
    while (remaining) {
        Item* item = ItemAt(--remaining);
        item->ReleaseObject();
    }
    items.Clear();
    extent.Set(0, 0);
    UpdateScrollbars(bounds);
}
// !FUNC 0x00405c40 END

// !FUNC 0x00405ca0 BEGIN
bool CListViewer::ScrollToItem(int index) {
    CDSRect rect(0, 0, 0, 0);
    ContentSize client;
    CListViewer_IndexToItemRect(index, &rect);
    rect.Offset(-scroll.x, -scroll.y);
    CListViewer_GetContentAreaSize(&client);
    const CDSImage::Point& position = scroll;
    if (layoutFlags & ByColumn) {
        if (rect.left < 0) {
            SetScrollbarValues(position.x + rect.left, position.y);
            return true;
        }
        if (rect.right > client.width) {
            SetScrollbarValues(position.x + (rect.right - client.width), position.y);
            return true;
        }
    } else {
        if (rect.top < 0) {
            SetScrollbarValues(position.x, position.y + rect.top);
            return true;
        }
        if (rect.bottom > client.height) {
            SetScrollbarValues(position.x, position.y + (rect.bottom - client.height));
            return true;
        }
    }
    return false;
}
// !FUNC 0x00405ca0 END

// !FUNC 0x00405dd0 BEGIN
void CListViewer::CDSView_SetRect(CDSRect* rect) {
    UpdateContentSize(*rect);
    CScroller::CDSView_SetRect(rect);
}
// !FUNC 0x00405dd0 END

// !FUNC 0x00405df0 BEGIN
CListViewer::Item* CListViewer::FirstVisibleItem() {
    return HitTestItem(scroll.x, scroll.y);
}
// !FUNC 0x00405df0 END

// !FUNC 0x00405e10 BEGIN
CListViewer::Item* CListViewer::NextVisibleItem(const Item* current) {
    int next = current->index + 1;
    if (next >= items.size)
        return 0;
    CDSRect rect(0, 0, 0, 0), visible(0, 0, 0, 0);
    CListViewer_IndexToItemRect(next, &rect);
    GetVisibleRect(&visible);
    return rect.Overlaps(visible) ? ItemAt(next) : 0;
}
// !FUNC 0x00405e10 END

// !FUNC 0x00406d00 BEGIN
void CListViewer::RenderContent(const RECT& area) {
    int tint = _Globals::WidgetStateFlags_ToTintColor(viewFlags & (Focused | Disabled));
    CDSRect rect(0, 0, 0, 0), visible(0, 0, 0, 0);
    CDSRect previous(0, 0, 0, 0);
    IDSImage* surface = dsApp->GetBackBuffer();
    GetContentRect(&rect);
    if (tint == CDSRasterBlit::FullOpacity)
        tint = ControlColor::ListOpacity;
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
void CListViewer::InsertItemAt(CItemInfo* item, int index) {
    if (index == Append)
        index = items.size;
    items.InsertAt(item, index);
    ReindexItemsFrom(index);
    UpdateContentSize(bounds);
    UpdateScrollbars(bounds);
    Invalidate(0, false);
}
// !FUNC 0x00407710 END

// !FUNC 0x00407f50 BEGIN
CListViewer::CListViewer() {}
// !FUNC 0x00407f50 END

// !FUNC 0x00407fd0 BEGIN
ClassRegEntry* CListViewer::GetObjectClassTable() {
    return &listViewerClass;
}
// !FUNC 0x00407fd0 END

// !FUNC 0x00407fe0 BEGIN
// !FUNC 0x00407fe0 END

// !FUNC 0x00407ff0 BEGIN
// !FUNC 0x00407ff0 END

// !FUNC 0x00408000 BEGIN
// !FUNC 0x00408000 END

// !FUNC 0x00408010 BEGIN
// !FUNC 0x00408010 END

// !FUNC 0x00408020 BEGIN
CListViewer::~CListViewer() {
    ClearContent();
}
// !FUNC 0x00408020 END

// !FUNC 0x004080d0 BEGIN
void CListViewer::SetItemSelected(int index, uchar select) {
    if ((layoutFlags & NoSelection) || index < 0 || index >= items.size)
        return;
    Item* item = ItemAt(index);
    if ((item->flags & Item::Selected) == static_cast<uint>(select != 0))
        return;
    if (select) {
        if (!(layoutFlags & MultipleSelection))
            ClearSelectedItems();
        item->flags |= Item::Selected;
        selected.Insert(item, 0, true);
    } else {
        item->flags &= ~Item::Selected;
        selected.Remove(item, 0);
    }
    SendEventIfPresent(parent, CDSEventRecord::Broadcast, GameEvent::SelectionChanged,
                       reinterpret_cast<uint>(this), 0);
    if (!ScrollToItem(index))
        InvalidateItem(item);
}
// !FUNC 0x004080d0 END

// !FUNC 0x004081a0 BEGIN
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
// !FUNC 0x00408330 END

// !FUNC 0x00408c00 BEGIN
CListViewer::CListViewer(ViewRect area, CDSImage::Point size, uint flags) : CScroller(area) {
    itemSize = size;
    layoutFlags = flags;
    UpdateContentSize(bounds);
}
// !FUNC 0x00408c00 END

// !FUNC 0x004082c0 BEGIN
void* __cdecl CListViewer::CreateObject() {
    return new CListViewer;
}
// !FUNC 0x004082c0 END

// !FUNC 0x0047b1a0 BEGIN
ClassRegEntry listViewerClass(CListViewer::ClassId, &scrollerClass, CListViewer::CreateObject);
// !FUNC 0x0047b1a0 END

// !FUNC 0x0047ded0 BEGIN
// !FUNC 0x0047ded0 END

// !FUNC 0x0047b1d0 BEGIN
ClassRegEntry itemInfoClass(CItemInfo::ClassId, &objectClass, CItemInfo::CreateObject);
// !FUNC 0x0047b1d0 END

// !FUNC 0x0047dee0 BEGIN
// !FUNC 0x0047dee0 END

// !FUNC 0x00403500 BEGIN
ClassRegEntry* CItemInfo::GetObjectClassTable() {
    return &itemInfoClass;
}
// !FUNC 0x00403500 END

// !FUNC 0x00434b10 BEGIN
CDSObject* CItemInfo::GetOwner() {
    return this;
}
// !FUNC 0x00434b10 END

// !FUNC 0x00404c50 BEGIN
void* CItemInfo::CreateObject() {
    return new CItemInfo;
}
// !FUNC 0x00404c50 END

// !FUNC 0x0047b200 BEGIN
ClassRegEntry listBoxItemClass(CListBoxItem::ClassId, &itemInfoClass, CListBoxItem::CreateObject);
// !FUNC 0x0047b200 END

// !FUNC 0x0047def0 BEGIN
// !FUNC 0x0047def0 END

// !FUNC 0x00404c70 BEGIN
ClassRegEntry* CListBoxItem::GetObjectClassTable() { return &listBoxItemClass; }
// !FUNC 0x00404c70 END

// !FUNC 0x00404cb0 BEGIN
// !FUNC 0x00404cb0 END

// !FUNC 0x004066c0 BEGIN
// !FUNC 0x004066c0 END

// !FUNC 0x0040b640 BEGIN
CListBoxItem::CListBoxItem(CDsString label)
    : CItemInfo(), text(label) {}
// !FUNC 0x0040b640 END

// !FUNC 0x0040b6d0 BEGIN
CListBoxItem::CListBoxItem(CDsString label, uint data)
    : CItemInfo(data), text(label) {}
// !FUNC 0x0040b6d0 END

// !FUNC 0x00404c80 BEGIN
CDsString CListBoxItem::GetItemText() const {
    return text;
}
// !FUNC 0x00404c80 END

// !FUNC 0x00406690 BEGIN
void* CListBoxItem::CreateObject() {
    return new CListBoxItem;
}
// !FUNC 0x00406690 END

// !FUNC 0x00405fc0 BEGIN
void CListBox::RenderItem(const RECT& bounds, const CItemInfo* entry) {
    const CListBoxItem* item = static_cast<const CListBoxItem*>(entry);
    if (!item->IsSelected())
        style.color = ControlColor::NormalTint;
    RECT area = bounds;
    area.left += TextInset;
    area.right -= TextInset;
    IDSImage* raster = dsApp->GetBackBuffer();
    const wchar_t* text = item->Text() ? item->Text() : emptyControlText;
    Font()->LayOutAndRender(text, &area, raster, style);
    style.color = CDSFont::TextStyle::UseGlyphColors;
}
// !FUNC 0x00405fc0 END

// !FUNC 0x00408200 BEGIN
CListBox::~CListBox() {}
// !FUNC 0x00408200 END

// !FUNC 0x00408290 BEGIN
ClassRegEntry* CListBox::GetObjectClassTable() {
    return &listBoxClass;
}
// !FUNC 0x00408290 END

// !FUNC 0x004082a0 BEGIN
// !FUNC 0x004082a0 END
// !FUNC 0x004082b0 BEGIN
// !FUNC 0x004082b0 END
// !FUNC 0x0040b130 BEGIN
// !FUNC 0x0040b130 END
// !FUNC 0x0040d0a0 BEGIN
// !FUNC 0x0040d0a0 END
// !FUNC 0x00408350 BEGIN
// !FUNC 0x00408350 END

// !FUNC 0x00408df0 BEGIN
void* __cdecl CListBox::Create() {
    return new CListBox;
}
// !FUNC 0x00408df0 END

// !FUNC 0x00408cc0 BEGIN
CListBox::CListBox(ViewRect bounds, int itemWidth, uint layoutFlags)
    : CListViewer(bounds, CDSImage::Point(itemWidth, RowHeight), layoutFlags) {
    font.Reset(static_cast<CDSFont*>(dsApp->resources->GetResource(CStaticText::DefaultFont, 0)));
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.flags = CDSFont::TextStyle::Middle;
    style.SetSpacing(1, 0);
    style.colors = defaultTextColors;
}
// !FUNC 0x00408cc0 END

// !FUNC 0x0047b230 BEGIN
ClassRegEntry listBoxClass(CListBox::ClassId, &listViewerClass, CListBox::Create);
// !FUNC 0x0047b230 END

// !FUNC 0x0047df00 BEGIN
// !FUNC 0x0047df00 END

// !FUNC 0x00403150 BEGIN
void CEdit::OnTimer(uint) {
    showCaret = !showCaret;
    Invalidate(0, false);
}
// !FUNC 0x00403150 END

// !FUNC 0x00403170 BEGIN
void CEdit::SaveViewData(void* data) {
    *static_cast<CDsString*>(data) = text;
}
// !FUNC 0x00403170 END

// !FUNC 0x00403190 BEGIN
uint CEdit::GetViewDataSize() { return sizeof(CDsString); }
// !FUNC 0x00403190 END

// !FUNC 0x00404530 BEGIN
uint CEdit::MeasureCharWidth(uchar character) {
    return font->GetCharWidth(character, style);
}
// !FUNC 0x00404530 END

// !FUNC 0x00404d10 BEGIN
CEdit::CEdit() : caretBounds(0, 0, 0, 0) {}
// !FUNC 0x00404d10 END

// !FUNC 0x00404dc0 BEGIN
ClassRegEntry* CEdit::GetObjectClassTable() {
    return &editClass;
}
// !FUNC 0x00404dc0 END

// !FUNC 0x00404dd0 BEGIN
// !FUNC 0x00404dd0 END

// !FUNC 0x00404df0 BEGIN
// !FUNC 0x00404df0 END

// !FUNC 0x00406050 BEGIN
CEdit::~CEdit() {}
// !FUNC 0x00406050 END

// !FUNC 0x00406100 BEGIN
void CEdit::Render() {
    IDSImage* surface = dsApp->GetBackBuffer();
    int color = _Globals::WidgetStateFlags_ToTintColor(viewFlags & (Focused | Disabled));
    DrawFrame(surface, screenBounds, color, 0);

    CDSRect area = screenBounds;
    area.left += TextInset;
    area.right -= TextInset;
    const wchar_t* line = text.Data();
    style.color = color;
    font->LayOutAndRender(line ? line : emptyControlText, &area, surface, style);
    style.color = CDSFont::TextStyle::UseGlyphColors;
    if (showCaret) {
        CDSRect cursor(0, 0, 0, 0);
        CDSRect::Size size = caretBounds.GetSize();
        cursor.SetOrigin(area.left + caretBounds.left - CaretPadding,
                         area.top + caretBounds.top - CaretPadding);
        cursor.BottomRight().Set(cursor.left + size.width, cursor.top + size.height);
        if (insertMode)
            cursor.top = cursor.bottom - UnderlineHeight;
        int limit = screenBounds.right - 3;
        if (cursor.right > limit)
            cursor.right = limit;
        surface->FillRect(&cursor, ControlColor::Text, ControlColor::CaretOpacity);
    }
}
// !FUNC 0x00406100 END

// !FUNC 0x00406230 BEGIN
CDsString CEdit::CharacterText(uchar character) {
    wchar_t result[] = {character, 0};
    return CDsString(result);
}
// !FUNC 0x00406230 END

// !FUNC 0x00406270 BEGIN
bool CEdit::AcceptText(CDsString) { return true; }
// !FUNC 0x00406270 END

// !FUNC 0x00406760 BEGIN
// !FUNC 0x00406760 END

// !FUNC 0x00406eb0 BEGIN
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
        caretBounds.right = caretBounds.left + MeasureCharWidth(current) + 2 * CaretPadding;
        return true;
    }
    return false;
}
// !FUNC 0x00406eb0 END

// !FUNC 0x00407020 BEGIN
void CEdit::RepositionCaret() {
    int position = caretPosition;
    caretPosition = NoCaret;
    MoveCaret(position);
}
// !FUNC 0x00407020 END

// !FUNC 0x00407040 BEGIN
void CEdit::OnEvent(ushort message, uint first, uint second) {
    CDSView::OnEvent(message, first, second);
    if (message == CDSEventRecord::FocusGained && first == reinterpret_cast<uint>(this)) {
        showCaret = true;
        insertMode = true;
        MoveCaret(text.Length());
        Scheduler_ResumeSlot(BlinkTimer, EventSlot::Now);
    } else if (message == CDSEventRecord::FocusLost && first == reinterpret_cast<uint>(this)) {
        showCaret = false;
        Scheduler_SuspendSlot(BlinkTimer);
    }
}
// !FUNC 0x00407040 END

// !FUNC 0x004070c0 BEGIN
bool CEdit::SetText(CDsString value, bool updateCaret) {
    if (text.Compare(value)) {
        CDSRect extent(0, 0, 0, 0);
        font->LayOutAndRender(CStaticText::DisplayText(value), &extent, 0, style);
        if (extent.right - extent.left + TextMargin > Width())
            return false;
        if (!AcceptText(value))
            return false;
        text = value;
        if (updateCaret)
            RepositionCaret();
        Invalidate(0, false);
        SendEventIfPresent(parent, CDSEventRecord::Broadcast, GameEvent::TextChanged,
                           reinterpret_cast<uint>(this), 0);
    }
    return true;
}
// !FUNC 0x004070c0 END

// !FUNC 0x00407760 BEGIN
CEdit::CEdit(ViewRect area, int lengthLimit, uint charSpacing, uint flags, uint fontId)
    : caretBounds(0, 0, 0, 0) {
    typedef CDSFont::TextStyle TextStyle;
    flags &= TextStyle::Horizontal | TextStyle::Monospace;
    font.Reset(static_cast<CDSFont*>(dsApp->resources->GetResource(fontId, 0)));
    style.SetSpacing(charSpacing, 0);
    style.flags = flags | TextStyle::Fit | TextStyle::Middle;
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.colors = defaultTextColors;
    area.CopyTo(bounds);
    bounds.bottom = bounds.top + EditHeight;
    maxLength = lengthLimit;
    caretPosition = NoCaret;
    showCaret = false;
    int height = font->lineHeight + 2 * CaretPadding;
    caretBounds.top = 0;
    caretBounds.bottom = height;
    MoveCaret(0);
    EnableEvents(CDSEventRecord::KeyDown | CDSEventRecord::Character |
                 CDSEventRecord::MouseDown | CDSEventRecord::Notify);
    EnableOptions(Focusable | ValidateOnExit);
    Scheduler_RegisterEventSlot(BlinkTimer, BlinkIntervalMs,
                                EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat);
}
// !FUNC 0x00407760 END

inline void CEdit::ResetBlink() {
    showCaret = true;
    Scheduler_SetEventLastFireMs(BlinkTimer, EventSlot::Now);
    Invalidate(0, false);
}

// !FUNC 0x004078f0 BEGIN
bool CEdit::CDSView_OnKeyDown(uchar key, bool systemKey) {
    if (systemKey || dsApp->keyState[VK_CONTROL])
        return false;

    bool changed = true;
    switch (key) {
    case VK_LEFT:
        changed = MoveCaret(caretPosition - 1);
        break;
    case VK_RIGHT:
        changed = MoveCaret(caretPosition + 1);
        break;
    case VK_HOME:
        changed = MoveCaret(0);
        break;
    case VK_END:
        changed = MoveCaret(text.Length());
        break;
    case VK_INSERT:
        insertMode = !insertMode;
        break;
    case VK_DELETE:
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
    case VK_BACK:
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
    if (changed)
        ResetBlink();
    return changed;
}
// !FUNC 0x004078f0 END

// !FUNC 0x00407b40 BEGIN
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
    if (accepted)
        ResetBlink();
    return accepted;
}
// !FUNC 0x00407b40 END

// !FUNC 0x00407d20 BEGIN
void CEdit::LoadViewData(const void* data) {
    SetText(*static_cast<const CDsString*>(data), true);
}
// !FUNC 0x00407d20 END

// !FUNC 0x0040ba00 BEGIN
// !FUNC 0x0040ba00 END

// !FUNC 0x0040ba10 BEGIN
// !FUNC 0x0040ba10 END

// !FUNC 0x004066e0 BEGIN
void* __cdecl CEdit::CreateObject() {
    return new CEdit;
}
// !FUNC 0x004066e0 END

// !FUNC 0x0047b260 BEGIN
ClassRegEntry editClass(CEdit::ClassId, &viewClass, CEdit::CreateObject);
// !FUNC 0x0047b260 END

// !FUNC 0x0047df10 BEGIN
// !FUNC 0x0047df10 END

// !FUNC 0x0047b290 BEGIN
CDSInterfaceLink editUpdatedLink(&editClass, &updatedInterface,
    CastClassInterface<CEdit, IDSUpdated>);
// !FUNC 0x0047b290 END

// !FUNC 0x0047df20 BEGIN
// !FUNC 0x0047df20 END

CDSObject* CEdit::GetOwner() {
    return this;
}

void CEdit::ReleaseObject() {
    delete this;
}

// !FUNC 0x004031a0 BEGIN
void CNumEdit::SaveViewData(void* data) {
    *static_cast<int*>(data) = value;
}
// !FUNC 0x004031a0 END

// !FUNC 0x00404550 BEGIN
bool CNumEdit::CanLoseFocus(int reason) {
    if (IsVisible() && static_cast<ushort>(reason) == CDSEventRecord::Accept)
        return value >= minimum && value <= maximum;
    return true;
}
// !FUNC 0x00404550 END

// !FUNC 0x00406290 BEGIN
bool CNumEdit::AcceptText(CDsString proposed) {
    value = proposed.ToInt();
    return true;
}
// !FUNC 0x00406290 END

// !FUNC 0x00406750 BEGIN
ClassRegEntry* CNumEdit::GetObjectClassTable() {
    return &numEditClass;
}
// !FUNC 0x00406750 END

// !FUNC 0x00407220 BEGIN
void CNumEdit::CNumEdit_SetValue(int number) {
    CDsString formatted;
    formatted.Assign(number);
    SetText(formatted, true);
}
// !FUNC 0x00407220 END

// !FUNC 0x004073e0 BEGIN
void* __cdecl CNumEdit::CreateObject() {
    return new CNumEdit;
}
// !FUNC 0x004073e0 END

// !FUNC 0x00407d50 BEGIN
CNumEdit::CNumEdit(ViewRect rect, int lengthLimit, int lower, int upper, uint charSpacing)
    : CEdit(rect, lengthLimit, charSpacing, CDSFont::TextStyle::Left, CStaticText::DefaultFont) {
    EnableOptions(ValidateOnExit);
    value = minimum = lower;
    maximum = upper;
}
// !FUNC 0x00407d50 END

// !FUNC 0x00407de0 BEGIN
bool CNumEdit::CDSView_OnChar(uchar character) {
    if (character >= '0' && character <= '9')
        return CEdit::CDSView_OnChar(character);
    return false;
}
// !FUNC 0x00407de0 END

// !FUNC 0x00407e00 BEGIN
void CNumEdit::LoadViewData(const void* data) {
    CNumEdit_SetValue(*static_cast<const int*>(data));
}
// !FUNC 0x00407e00 END

// !FUNC 0x0047b2c0 BEGIN
ClassRegEntry numEditClass(CNumEdit::ClassId, &editClass, CNumEdit::CreateObject);
// !FUNC 0x0047b2c0 END

// !FUNC 0x0047df30 BEGIN
// !FUNC 0x0047df30 END
