#include "CProgressBar.h"
#include "CDSApp.h"
#include "CDSClassRegistry.h"
#include "CDSRasterBlit.h"

ClassRegEntry progressBarClass(CProgressBar::ClassId, &viewClass, CProgressBar::CreateObject);

void CProgressBar::StoreAndInvalidate(uint value, uint maximum) {
    total = maximum;
    current = value;
    Invalidate(0, false);
}

ClassRegEntry* CProgressBar::GetObjectClassTable() {
    return &progressBarClass;
}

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

void* CProgressBar::CreateObject() {
    return new CProgressBar;
}

CProgressBar::CProgressBar(ViewRect area) : CDSView(*area.AsRect()) {
    current = 0;
    total = 0;
}
