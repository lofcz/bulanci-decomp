#include "CColorSet.h"
#include "_Globals.h"
#include "CDSApp.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047b650 BEGIN
ClassRegEntry colorSetClass(0x7e6, &DAT_004b3bac, CColorSet::Create);
// !FUNC 0x0047b650 END

// !FUNC 0x0047e060 BEGIN
// Compiler-generated exit callback for colorSetClass.
// !FUNC 0x0047e060 END

// The linker folded these view data methods with CRadio.
uint CColorSet::GetViewDataSize() {
    return 1;
}

void CColorSet::SaveViewData(void* data) {
    *static_cast<uchar*>(data) = colorIndex;
}

// !FUNC 0x0040aed0 BEGIN
/* 40AED0-40AFCB 000FB */
void CColorSet::Render() {
    const RECT& rect = screenBounds;
    ushort state = viewFlags & Focused;
    int tint = _Globals::WidgetStateFlags_ToTintColor(state);
    CDSImage::Raster* canvas = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
    palette->opacity = static_cast<uchar>(tint);
    CDSRect area(0, 0, 0, 0);
    area.SetOrigin(screenBounds.left + 1, screenBounds.top + 1);
    int right = area.left + palette->dimensions.x;
    int bottom = area.top + palette->dimensions.y;
    area.right = right;
    area.bottom = bottom;
    canvas->BlitDispatch(&area, palette, 0, 0);
    if (colorIndex != 0xff) {
        area.left = ((rect.right - rect.left - 11) / 4 + 3) * (colorIndex % 4) + screenBounds.left;
        area.top = ((rect.bottom - rect.top - 5) / 2 + 3) * (colorIndex / 4) + screenBounds.top;
        area.SetCorner(area.left + 20, area.top + 15);
        canvas->DrawRectOutline(&area, 0xeeeeee, tint);
    }
}
// !FUNC 0x0040aed0 END

// !FUNC 0x0040b780 BEGIN
/* 40B780-40B786 00006 */
ClassRegEntry* CColorSet::GetObjectClassTable() {
    return &colorSetClass;
}
// !FUNC 0x0040b780 END

// !FUNC 0x0040b790 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040b790 END

// !FUNC 0x0040b7a0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040b7a0 END

// !FUNC 0x0040b7b0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040b7b0 END

// !FUNC 0x0040b7c0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040b7c0 END

// !FUNC 0x0040cc60 BEGIN
/* 40CC60-40CCB5 00055 */
void CColorSet::SetColorIndex(uchar index) {
    if (index > 7)
        index = 7;
    if (index != colorIndex) {
        colorIndex = index;
        Invalidate(0, false);
        IDSEventHandler::SendEventIfPresent(static_cast<IDSEventHandler*>(parent),
            0x400, 0xd1, (colorIndex << 8) + team, 0);
    }
}
// !FUNC 0x0040cc60 END

// !FUNC 0x0040ccc0 BEGIN
/* 40CCC0-40CCD0 00010 */
void CColorSet::LoadViewData(const void* data) {
    SetColorIndex(*static_cast<const uchar*>(data));
}
// !FUNC 0x0040ccc0 END

// !FUNC 0x0040e9f0 BEGIN
/* 40E9F0-40EA7D 0008D */
void* __cdecl CColorSet::Create() {
    return new CColorSet;
}
// !FUNC 0x0040e9f0 END

// !FUNC 0x0040ea80 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040ea80 END

// !FUNC 0x0040f580 BEGIN
/* 40F580-40F60B 0008B */
void CColorSet::OnMouseDown(const int* point, ushort buttons) {
    if (!AcquireKeyboardFocus())
        return;
    CDSRect::Corner local = {point[0], point[1]};
    local.Offset(-screenBounds.left, -screenBounds.top);
    CDSRect::Size size = bounds.GetSize();
    int clippedX = local.x > size.width - 2 ? size.width - 2 : local.x;
    local.x = (clippedX < 0 ? 0 : clippedX) / 20;
    int clippedY = local.y > size.height - 2 ? size.height - 2 : local.y;
    local.y = (clippedY < 0 ? 0 : clippedY) / 15;
    SetColorIndex(static_cast<uchar>(local.y * 4 + local.x));
}
// !FUNC 0x0040f580 END

// !FUNC 0x0040ffd0 BEGIN
/* 40FFD0-4100C3 000F3 */
CColorSet::CColorSet(int x, int y, uchar teamIndex) {
    CDSRect& rect = bounds;
    rect.left = x;
    rect.top = y;
    colorIndex = 0xff;
    team = teamIndex;
    options |= Focusable;
    CDSObject* resource = static_cast<CDSApp*>(DAT_004b3b88)->resources->GetResource(0x10013, 0);
    if (palette.image)
        palette.image->Release();
    if (resource)
        palette.image = static_cast<CDSImage::Raster*>(resource->CheckedCast(DAT_004b8268.id));
    const CDSImage::Point& size = palette->dimensions;
    const RECT& base = bounds;
    const long right = size.x + base.left + 2;
    const long bottom = size.y + base.top + 2;
    rect.right = right;
    rect.bottom = bottom;
    EnableEvents(0x10);
}
// !FUNC 0x0040ffd0 END

