#include "CColorSwitch.h"
#include "CGame.h"
#include "CControls.h"
#include "CDSApp.h"
#include "CDSClassRegistry.h"
#include "GameResource.h"

ClassRegEntry CColorSwitch::classInfo(ClassId, &CDSView::classInfo, CreateObject);

inline CColorSwitch::CColorSwitch() {}

uint CColorSwitch::GetViewDataSize() {
    return sizeof(selected);
}

void CColorSwitch::SaveViewData(void* data) {
    *static_cast<uchar*>(data) = selected;
}

void CColorSwitch::OnEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::ColorSelected)
        Invalidate(0, false);
    else
        CDSView::OnEvent(message, first, second);
}

void CColorSwitch::SetSelected(uchar value) {
    if (selected != value) {
        selected = value;
        Invalidate(0, false);
    }
}

void CColorSwitch::LoadViewData(const void* data) {
    SetSelected(*static_cast<const uchar*>(data));
}

ClassRegEntry* CColorSwitch::GetObjectClassTable() {
    return &classInfo;
}

void CColorSwitch::Render() {
    const uchar playerCount = game->LocalPlayerCount();
    uchar i = 0;
    const uchar firstPlayer = game->FirstLocalPlayer();
    CDSRect area(0, 0, 0, 0);
    area.SetOrigin(screenBounds.left + Border, screenBounds.top + Border);
    area.SetCorner(area.left + SwatchWidth, area.top + colorStrip->dimensions.y);
    IDSImage* canvas = dsApp->GetBackBuffer();
    for (; i < playerCount; ++i) {
        uchar color = game->GetPlayerColor(firstPlayer + i);
        CDSRect source(0, 0, 0, 0);
        source.SetOrigin(color * SwatchWidth, 0);
        source.bottom = area.bottom - area.top;
        source.right = source.left + (area.right - area.left);
        canvas->BlitDispatch(&area, colorStrip, &source, 0);
        area.Offset(SwatchStep, 0);
    }
    if (selected != NoSelection) {
        area.SetOrigin(screenBounds.left + selected * SwatchStep, screenBounds.top);
        area.SetCorner(
            area.left + SwatchWidth + 2 * Border, area.top + colorStrip->dimensions.y + 2 * Border);
        canvas->DrawRectOutline(&area, ControlColor::White, ControlColor::FocusTint);
    }
}

static inline int MaxValue(int left, int right) {
    return left < right ? right : left;
}

void CColorSwitch::OnMouseDown(const IDSImage::Point* point, ushort) {
    int last = game->LocalPlayerCount() - 1;
    int index = (point->x - screenBounds.left) / SwatchStep;
    int clipped = index > last ? last : index;
    SetSelected(static_cast<uchar>(MaxValue(clipped, 0)));
}

void* __cdecl CColorSwitch::CreateObject() {
    return new CColorSwitch;
}

CColorSwitch::CColorSwitch(int x, int y, CGame* owner) {
    game = owner;
    IDSStorage* resources = dsApp->resources;
    colorStrip.AssignResource(resources->GetResource(GameResource::ColorStripImage, 0));
    bounds.SetOrigin(x, y);
    bounds.right = bounds.left + game->LocalPlayerCount() * SwatchStep + Border;
    bounds.bottom = bounds.top + colorStrip->dimensions.y + 2 * Border;
    selected = 0;
    EnableEvents(CDSEventRecord::MouseDown | CDSEventRecord::Notify);
}
