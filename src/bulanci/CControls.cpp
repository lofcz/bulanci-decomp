#include "CControls.h"
#include "CDSApp.h"

int ControlColor::GetTint(ushort flags) {
    if (flags & CDSView::Disabled)
        return ControlColor::DisabledTint;
    return (flags & CDSView::Focused) ? ControlColor::FocusTint : ControlColor::NormalTint;
}

static inline void Inset(CDSRect& area, int border) {
    area.Offset(border, border);
    area.BottomRight().Offset(-2 * border, -2 * border);
}

void DrawFrame(IDSImage* buffer, const RECT& bounds, int alpha, uint fill) {
    CDSRect area = bounds;
    buffer->DrawRectOutline(&area, ControlColor::FrameEdge, alpha);
    Inset(area, 1);
    buffer->DrawRectOutline(&area, ControlColor::FrameGroove, alpha);
    Inset(area, 1);
    buffer->DrawRectOutline(&area, ControlColor::FrameEdge, alpha);
    if (fill != ControlColor::NoFill) {
        Inset(area, 1);
        buffer->FillRect(&area, fill, alpha);
    }
}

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

void CRadio::Render() {
    int side = images[Unchecked]->dimensions.y;
    RECT icon, label;
    SetRadioIconRect(icon, screenBounds, side);
    SetRadioLabelRect(label, screenBounds.right - screenBounds.left, side, screenBounds);
    uint tint = ControlColor::GetTint(viewFlags & ControlColor::StateMask);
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

void CStaticText::Render() {
    if (!useGlyphColors) {
        style.color = ControlColor::FocusTint;
        if (viewFlags & Disabled)
            style.color = ControlColor::DisabledTint;
    }
    RECT area = screenBounds;
    IDSImage* surface = dsApp->GetBackBuffer();
    font->LayOutAndRender(DisplayText(label), &area, surface, style);
    style.color = CDSFont::TextStyle::UseGlyphColors;
}

void CWindow::Render() {
    CDSImage::Raster* buffer = dsApp->GetBackBuffer();
    if (fillBackground)
        DrawFrame(buffer, screenBounds, ControlColor::WindowOpacity, 0);
    CDSView::Render();
}

void CButton::Render() {
    int color = ControlColor::GetTint(viewFlags & ControlColor::StateMask);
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

void CScroller::Render() {
    CDSView::Render();
    IDSImage* surface = dsApp->GetBackBuffer();
    int tint = ControlColor::GetTint(viewFlags & ControlColor::StateMask);
    DrawFrame(surface, screenBounds, tint, ControlColor::NoFill);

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

void CListViewer::RenderContent(const RECT& area) {
    int tint = ControlColor::GetTint(viewFlags & ControlColor::StateMask);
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
        GetItemRect(item->index, &rect);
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

void CListBox::RenderItem(const RECT& bounds, const CItemInfo* entry) {
    const CListBoxItem* item = static_cast<const CListBoxItem*>(entry);
    if (!item->IsSelected())
        style.color = ControlColor::NormalTint;
    RECT area = bounds;
    area.left += TextInset;
    area.right -= TextInset;
    IDSImage* raster = dsApp->GetBackBuffer();
    const wchar_t* text = item->Text() ? item->Text() : CDsString::emptyText;
    Font()->LayOutAndRender(text, &area, raster, style);
    style.color = CDSFont::TextStyle::UseGlyphColors;
}

void CEdit::Render() {
    IDSImage* surface = dsApp->GetBackBuffer();
    int color = ControlColor::GetTint(viewFlags & ControlColor::StateMask);
    DrawFrame(surface, screenBounds, color, 0);

    CDSRect area = screenBounds;
    area.left += TextInset;
    area.right -= TextInset;
    const wchar_t* line = text.Data();
    style.color = color;
    font->LayOutAndRender(line ? line : CDsString::emptyText, &area, surface, style);
    style.color = CDSFont::TextStyle::UseGlyphColors;
    if (showCaret) {
        CDSRect cursor(0, 0, 0, 0);
        CDSRect::Size size = caretBounds.GetSize();
        cursor.SetOrigin(area.left + caretBounds.left - CaretPadding,
                         area.top + caretBounds.top - CaretPadding);
        cursor.BottomRight().Set(cursor.left + size.width, cursor.top + size.height);
        if (insertMode)
            cursor.top = cursor.bottom - UnderlineHeight;
        int limit = screenBounds.right - ControlLayout::FrameWidth;
        if (cursor.right > limit)
            cursor.right = limit;
        surface->FillRect(&cursor, ControlColor::Text, ControlColor::CaretOpacity);
    }
}
