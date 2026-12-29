#include "CColorSet.h"
#include "GameEvent.h"
#include "_Globals.h"
#include "CDSApp.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047b650 BEGIN
ClassRegEntry colorSetClass(0x7e6, &DAT_004b3bac, CColorSet::Create);
// !FUNC 0x0047b650 END

// !FUNC 0x0047e060 BEGIN
// !FUNC 0x0047e060 END

uint CColorSet::GetViewDataSize() {
    return sizeof(colorIndex);
}

void CColorSet::SaveViewData(void* data) {
    *static_cast<uchar*>(data) = colorIndex;
}

// !FUNC 0x0040aed0 BEGIN
void CColorSet::Render() {
    const RECT& rect = screenBounds;
    ushort state = viewFlags & Focused;
    int tint = _Globals::WidgetStateFlags_ToTintColor(state);
    IDSImage* canvas = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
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
// !FUNC 0x0040aed0 END

// !FUNC 0x0040b780 BEGIN
ClassRegEntry* CColorSet::GetObjectClassTable() {
    return &colorSetClass;
}
// !FUNC 0x0040b780 END

// !FUNC 0x0040b790 BEGIN
// !FUNC 0x0040b790 END

// !FUNC 0x0040b7a0 BEGIN
// !FUNC 0x0040b7a0 END

// !FUNC 0x0040b7b0 BEGIN
// !FUNC 0x0040b7b0 END

// !FUNC 0x0040b7c0 BEGIN
// !FUNC 0x0040b7c0 END

// !FUNC 0x0040cc60 BEGIN
void CColorSet::SetColorIndex(uchar index) {
    if (index > ColorCount - 1)
        index = ColorCount - 1;
    if (index != colorIndex) {
        colorIndex = index;
        Invalidate(0, false);
        SendEventIfPresent(parent, CDSEventRecord::Broadcast, GameEvent::ColorSelected,
                           (colorIndex << 8) + team, 0);
    }
}
// !FUNC 0x0040cc60 END

// !FUNC 0x0040ccc0 BEGIN
void CColorSet::LoadViewData(const void* data) {
    SetColorIndex(*static_cast<const uchar*>(data));
}
// !FUNC 0x0040ccc0 END

// !FUNC 0x0040e9f0 BEGIN
void* __cdecl CColorSet::Create() {
    return new CColorSet;
}
// !FUNC 0x0040e9f0 END

// !FUNC 0x0040ea80 BEGIN
// !FUNC 0x0040ea80 END

// !FUNC 0x0040f580 BEGIN
void CColorSet::OnMouseDown(const int* point, ushort) {
    if (!AcquireKeyboardFocus())
        return;
    CDSRect::Corner local = {point[0], point[1]};
    local.Offset(-screenBounds.left, -screenBounds.top);
    CDSRect::Size size = bounds.GetSize();
    int clippedX = local.x > size.width - 2 * Border ? size.width - 2 * Border : local.x;
    local.x = (clippedX < 0 ? 0 : clippedX) / CellWidth;
    int clippedY = local.y > size.height - 2 * Border ? size.height - 2 * Border : local.y;
    local.y = (clippedY < 0 ? 0 : clippedY) / CellHeight;
    SetColorIndex(static_cast<uchar>(local.y * Columns + local.x));
}
// !FUNC 0x0040f580 END

// !FUNC 0x0040ffd0 BEGIN
CColorSet::CColorSet(int x, int y, uchar teamIndex) {
    CDSRect& rect = bounds;
    rect.SetOrigin(x, y);
    colorIndex = NoColor;
    team = teamIndex;
    options |= Focusable;
    IDSStorage* resources = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    palette.AssignResource(resources->GetResource(PaletteImage, 0));
    const IDSImage::Point& size = palette->dimensions;
    const RECT& base = bounds;
    const long right = size.x + base.left + 2 * Border;
    const long bottom = size.y + base.top + 2 * Border;
    rect.SetCorner(right, bottom);
    EnableEvents(CDSEventRecord::MouseDown);
}
// !FUNC 0x0040ffd0 END

