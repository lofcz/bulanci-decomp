#include "CProgressBar.h"
#include "CDSApp.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047b800 BEGIN
ClassRegEntry progressBarClass(0x7fd, reinterpret_cast<ClassRegEntry*>(&DAT_004b3bac), CProgressBar::CreateObject);
// !FUNC 0x0047b800 END

// !FUNC 0x0047e0f0 BEGIN
// Compiler-generated cleanup for progressBarClass.
// !FUNC 0x0047e0f0 END

// !FUNC 0x0040ab90 BEGIN
/* 40AB90-40ABB5 00025 */
void CProgressBar::StoreAndInvalidate(uint value, uint maximum) {
    total = maximum;
    current = value;
    Invalidate(0, false);
}
// !FUNC 0x0040ab90 END

// !FUNC 0x0040ad80 BEGIN
/* 40AD80-40AD86 00006 */
char** CProgressBar::GetObjectClassTable() {
    return reinterpret_cast<char**>(&progressBarClass);
}
// !FUNC 0x0040ad80 END

// !FUNC 0x0040b1f0 BEGIN
/* 40B1F0-40B28E 0009E */
void CProgressBar::Render() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    CDSImage::Raster* target = app->GetBackBuffer();
    const RECT& area = screenBounds;
    target->DrawRectOutline(&area, 0, 0xffffff);
    if (total) {
        RECT filled;
        filled.left = screenBounds.left + 1;
        filled.right = screenBounds.left + 1 + int(__int64(area.right - area.left - 2) * current / total);
        filled.top = screenBounds.top + 1;
        filled.bottom = screenBounds.bottom - 1;
        target->FillRect(&filled, 0xa0a0a0, 0xffffff);
    }
}
// !FUNC 0x0040b1f0 END

// !FUNC 0x0040bd50 BEGIN
/* 40BD50-40BDC1 00071 */
void* CProgressBar::CreateObject() {
    return new CProgressBar;
}
// !FUNC 0x0040bd50 END

// !FUNC 0x0040df70 BEGIN
/* 40DF70-40DFA6 00036 */
CProgressBar::CProgressBar(ViewRect area)
    : CDSView(reinterpret_cast<const RECT&>(area)) {
    current = 0;
    total = 0;
}
// !FUNC 0x0040df70 END

