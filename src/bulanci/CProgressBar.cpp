#include "CProgressBar.h"
#include "CDSApp.h"
#include "CDSClassRegistry.h"
#include "CDSRasterBlit.h"

// !FUNC 0x0047b800 BEGIN
ClassRegEntry progressBarClass(CProgressBar::ClassId, &viewClass, CProgressBar::CreateObject);
// !FUNC 0x0047b800 END

// !FUNC 0x0047e0f0 BEGIN
// !FUNC 0x0047e0f0 END

// !FUNC 0x0040ab90 BEGIN
void CProgressBar::StoreAndInvalidate(uint value, uint maximum) {
    total = maximum;
    current = value;
    Invalidate(0, false);
}
// !FUNC 0x0040ab90 END

// !FUNC 0x0040ad80 BEGIN
ClassRegEntry* CProgressBar::GetObjectClassTable() {
    return &progressBarClass;
}
// !FUNC 0x0040ad80 END

// !FUNC 0x0040b1f0 BEGIN
void CProgressBar::Render() {
    IDSImage* target = dsApp->GetBackBuffer();
    const RECT& area = screenBounds;
    target->DrawRectOutline(&area, 0, CDSRasterBlit::FullOpacity);
    if (total) {
        RECT filled;
        filled.left = screenBounds.left + BorderWidth;
        filled.right = screenBounds.left + BorderWidth +
            int(longlong(area.right - area.left - 2 * BorderWidth) * current / total);
        filled.top = screenBounds.top + BorderWidth;
        filled.bottom = screenBounds.bottom - BorderWidth;
        target->FillRect(&filled, FillColor, CDSRasterBlit::FullOpacity);
    }
}
// !FUNC 0x0040b1f0 END

// !FUNC 0x0040bd50 BEGIN
void* CProgressBar::CreateObject() {
    return new CProgressBar;
}
// !FUNC 0x0040bd50 END

// !FUNC 0x0040df70 BEGIN
CProgressBar::CProgressBar(ViewRect area) : CDSView(*area.AsRect()) {
    current = 0;
    total = 0;
}
// !FUNC 0x0040df70 END

