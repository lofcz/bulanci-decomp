#include "CColorSwitch.h"
#include "CGame.h"
#include "CControls.h"
#include "CDSApp.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047b890 BEGIN
ClassRegEntry colorSwitchClass(CColorSwitch::ClassId, &viewClass, CColorSwitch::Create);
// !FUNC 0x0047b890 END

// !FUNC 0x0047e120 BEGIN
// !FUNC 0x0047e120 END

inline CColorSwitch::CColorSwitch() {}

uint CColorSwitch::GetViewDataSize() {
    return sizeof(selected);
}

void CColorSwitch::SaveViewData(void* data) {
    *static_cast<uchar*>(data) = selected;
}

// !FUNC 0x0040aa10 BEGIN
void CColorSwitch::OnEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::ColorSelected)
        Invalidate(0, false);
    else
        CDSView::OnEvent(message, first, second);
}
// !FUNC 0x0040aa10 END

// !FUNC 0x0040aa40 BEGIN
void CColorSwitch::CColorSwitch_SetSelected(uchar value) {
    if (selected != value) {
        selected = value;
        Invalidate(0, false);
    }
}
// !FUNC 0x0040aa40 END

// !FUNC 0x0040aa60 BEGIN
void CColorSwitch::LoadViewData(const void* data) {
    CColorSwitch_SetSelected(*static_cast<const uchar*>(data));
}
// !FUNC 0x0040aa60 END

// !FUNC 0x0040b950 BEGIN
ClassRegEntry* CColorSwitch::GetObjectClassTable() {
    return &colorSwitchClass;
}
// !FUNC 0x0040b950 END

// !FUNC 0x0040b960 BEGIN
// !FUNC 0x0040b960 END

// !FUNC 0x0040b970 BEGIN
// !FUNC 0x0040b970 END

// !FUNC 0x0040b980 BEGIN
// !FUNC 0x0040b980 END

// !FUNC 0x0040b990 BEGIN
// !FUNC 0x0040b990 END

// !FUNC 0x0040ccd0 BEGIN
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
        area.SetCorner(area.left + SwatchWidth + 2 * Border, area.top + colorStrip->dimensions.y + 2 * Border);
        canvas->DrawRectOutline(&area, 0xffffff, ControlColor::FocusTint);
    }
}
// !FUNC 0x0040ccd0 END

static inline int MaxValue(int left, int right) {
    return left < right ? right : left;
}

// !FUNC 0x0040ce00 BEGIN
void CColorSwitch::OnMouseDown(const int* point, ushort) {
    int last = game->LocalPlayerCount() - 1;
    int index = (point[0] - screenBounds.left) / SwatchStep;
    int clipped = index > last ? last : index;
    CColorSwitch_SetSelected(static_cast<uchar>(MaxValue(clipped, 0)));
}
// !FUNC 0x0040ce00 END

// !FUNC 0x0040ebf0 BEGIN
void* __cdecl CColorSwitch::Create() {
    return new CColorSwitch;
}
// !FUNC 0x0040ebf0 END

// !FUNC 0x0040ec80 BEGIN
// !FUNC 0x0040ec80 END

// !FUNC 0x004100d0 BEGIN
CColorSwitch::CColorSwitch(int x, int y, CGame* owner) {
    game = owner;
    IDSStorage* resources = dsApp->resources;
    colorStrip.AssignResource(resources->GetResource(ColorStripImage, 0));
    bounds.SetOrigin(x, y);
    bounds.right = bounds.left + game->LocalPlayerCount() * SwatchStep + Border;
    bounds.bottom = bounds.top + colorStrip->dimensions.y + 2 * Border;
    selected = 0;
    EnableEvents(CDSEventRecord::MouseDown | CDSEventRecord::Notify);
}
// !FUNC 0x004100d0 END

