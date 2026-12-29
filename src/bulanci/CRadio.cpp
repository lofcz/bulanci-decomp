#include "CControls.h"
#include "GameEvent.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "GameResource.h"
#include "GameSound.h"

uint CRadio::imageKeys[ImageCount] = {
    GameResource::RadioUnchecked, GameResource::RadioUncheckedHover,
    GameResource::RadioChecked, GameResource::RadioCheckedHover,
    GameResource::RadioPressed
};
uint CRadio::fontKey = GameResource::DefaultFont;

ClassRegEntry CRadio::classInfo(ClassId, &CDSView::classInfo, CreateObject);

void* CRadio::CreateObject() {
    return new CRadio;
}

void CRadio::SetItemEnabled(int index, bool enabled) {
    Option* item = OptionAt(index);
    if (enabled)
        item->flags &= ~Option::Disabled;
    else
        item->flags |= Option::Disabled;
    Invalidate(0, false);
}

void CRadio::OnMouseDown(const IDSImage::Point*, ushort buttons) {
    if (AcquireKeyboardFocus() && buttons == MK_LBUTTON && hovered != NoOption) {
        pressed = hovered;
        CaptureMouse();
        Invalidate(0, false);
        tracking = true;
        CDSAudioPlayer::PlayAndRelease(GameSound::CreateCue(CDSAudioBank::RadioPressSample));
    }
}

uint CRadio::GetViewDataSize() {
    return sizeof(selected);
}

void CRadio::OnMouseLeave(const IDSImage::Point*) {
    hovered = NoOption;
    Invalidate(0, false);
}

void CRadio::SetSelected(uchar index) {
    if (index != selected) {
        selected = index;
        SendControlEvent(CDSEventRecord::Broadcast, GameEvent::RadioChanged);
        Invalidate(0, false);
    }
}

void CRadio::LoadViewData(const void* data) {
    SetSelected(*static_cast<const uchar*>(data));
}

void CRadio::OnMouseUp(const IDSImage::Point*, ushort buttons) {
    if ((buttons & MK_LBUTTON) && pressed != NoOption) {
        ReleaseMouseCapture();
        tracking = false;
        if (hovered == pressed)
            SetSelected(pressed);
        Invalidate(0, false);
        pressed = NoOption;
    }
}

CRadio::CRadio() {}

ClassRegEntry* CRadio::GetObjectClassTable() {
    return &classInfo;
}

CRadio::~CRadio() {
    int remaining = choices.size;
    while (remaining)
        delete OptionAt(--remaining);
    choices.Clear();
}

CRadio::CRadio(CDSImage::Point location) {
    IDSStorage* catalog = dsApp->resources;
    CDSRect::Corner& end = bounds.BottomRight();
    end.Set(location.x, location.y);
    bounds.TopLeft().Set(end);
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.flags = CDSFont::TextStyle::Middle;
    style.SetSpacing(2, 0);
    font.Reset(catalog->GetResourceAs<CDSFont>(fontKey));
    for (int i = 0; i < ImageCount; ++i)
        images[i].AssignResource(catalog->GetResource(imageKeys[i], 0));
    hovered = pressed = selected = NoOption;
    style.colors = CStaticText::defaultColors;
    tracking = false;
    EnableEvents(CDSEventRecord::MouseEvents);
    EnableOptions(Focusable);
}

void CRadio::SaveViewData(void* data) {
    *static_cast<uchar*>(data) = selected;
}

void CRadio::AddOption(CDsString label, uint flags) {
    style.flags |= CDSFont::TextStyle::Fit;
    CDSRect text(0, 0, 0, 0);
    font->LayOutAndRender(CStaticText::DisplayText(label), &text, 0, style);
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

uchar CRadio::HitTestRowAtPoint(const IDSImage::Point* point) {
    if (!Contains(screenBounds, point->x, point->y))
        return NoOption;
    int row = (point->y - screenBounds.top) / (images[Unchecked]->dimensions.y + RowGap);
    if (row < 0 || row >= choices.size)
        return NoOption;
    Option* item = OptionAt(row);
    return (item->flags & Option::Disabled) ? NoOption : row;
}

void CRadio::UpdateHover(const IDSImage::Point* point) {
    uchar row = HitTestRowAtPoint(point);
    if (row != hovered) {
        hovered = row;
        Invalidate(0, false);
    }
}

void CRadio::OnMouseMove(const IDSImage::Point* point) {
    UpdateHover(point);
}

void CRadio::OnMouseEnter(const IDSImage::Point* point) {
    UpdateHover(point);
}
