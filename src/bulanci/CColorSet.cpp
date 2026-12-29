#include "CColorSet.h"
#include "GameEvent.h"
#include "CControls.h"
#include "CDSApp.h"
#include "CDSClassRegistry.h"
#include "GameResource.h"

ClassRegEntry colorSetClass(CColorSet::ClassId, &viewClass, CColorSet::Create);

uint CColorSet::GetViewDataSize() {
    return sizeof(colorIndex);
}

void CColorSet::SaveViewData(void* data) {
    *static_cast<uchar*>(data) = colorIndex;
}

void CColorSet::Render() {
    const RECT& rect = screenBounds;
    ushort state = viewFlags & Focused;
    int tint = ControlColor::GetTint(state);
    IDSImage* canvas = dsApp->GetBackBuffer();
    palette->opacity = static_cast<uchar>(tint);
    CDSRect area(0, 0, 0, 0);
    area.SetOrigin(screenBounds.left + Border, screenBounds.top + Border);
    area.SetSize(palette->dimensions);
    canvas->BlitDispatch(&area, palette, 0, 0);
    if (colorIndex != NoColor) {
        const int horizontalPadding = 2 * Border + (Columns - 1) * Spacing;
        const int verticalPadding = 2 * Border + (Rows - 1) * Spacing;
        area.left = ((rect.right - rect.left - horizontalPadding) / Columns + Spacing) *
                    (colorIndex % Columns) + screenBounds.left;
        area.top = ((rect.bottom - rect.top - verticalPadding) / Rows + Spacing) *
                   (colorIndex / Columns) + screenBounds.top;
        area.SetCorner(area.left + CellWidth, area.top + CellHeight);
        canvas->DrawRectOutline(&area, 0xeeeeee, tint);
    }
}

ClassRegEntry* CColorSet::GetObjectClassTable() {
    return &colorSetClass;
}

void CColorSet::SetColorIndex(uchar index) {
    if (index > ColorCount - 1)
        index = ColorCount - 1;
    if (index != colorIndex) {
        colorIndex = index;
        Invalidate(0, false);
        SendEventIfPresent(parent, CDSEventRecord::Broadcast, GameEvent::ColorSelected,
                           GameEvent::ColorData(player, colorIndex), 0);
    }
}

void CColorSet::LoadViewData(const void* data) {
    SetColorIndex(*static_cast<const uchar*>(data));
}

void* __cdecl CColorSet::Create() {
    return new CColorSet;
}

void CColorSet::OnMouseDown(const IDSImage::Point* point, ushort) {
    if (!AcquireKeyboardFocus())
        return;
    CDSRect::Corner local = {point->x, point->y};
    local.Offset(-screenBounds.left, -screenBounds.top);
    CDSRect::Size size = bounds.GetSize();
    int clippedX = local.x > size.width - 2 * Border ? size.width - 2 * Border : local.x;
    local.x = (clippedX < 0 ? 0 : clippedX) / CellWidth;
    int clippedY = local.y > size.height - 2 * Border ? size.height - 2 * Border : local.y;
    local.y = (clippedY < 0 ? 0 : clippedY) / CellHeight;
    SetColorIndex(static_cast<uchar>(local.y * Columns + local.x));
}

CColorSet::CColorSet(int x, int y, uchar playerIndex) {
    CDSRect& rect = bounds;
    rect.SetOrigin(x, y);
    colorIndex = NoColor;
    player = playerIndex;
    EnableOptions(Focusable);
    IDSStorage* resources = dsApp->resources;
    palette.AssignResource(resources->GetResource(GameResource::PaletteImage, 0));
    const IDSImage::Point& size = palette->dimensions;
    const RECT& base = bounds;
    const long right = size.x + base.left + 2 * Border;
    const long bottom = size.y + base.top + 2 * Border;
    rect.SetCorner(right, bottom);
    EnableEvents(CDSEventRecord::MouseDown);
}
